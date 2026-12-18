//! A unit that lay unsensed: one the tray holds though nothing here
//! sensed it, as narrowly as what now comes to sense it does, at
//! some time since a receptor last said it.
//!
//! A receptor reads what is sensed and no more, so what the tray
//! holds of a unit nothing senses is as old as its last saying, and
//! its source may have moved since with no reader to see it. A
//! sense of a wider unit keeps it no fresher for one that comes to
//! sense it more narrowly: what a wider unit's reading says is its
//! reader's to choose ([`crate::sense::cover`]), as a repository's
//! says the open changes it is shown and the ending only of one it
//! had seen open, so a change read by its number before may end
//! beneath a sense of its repository and be said no more. The
//! tray keeps it all the same, a day past that saying, for the
//! records that stand again by it ([`super::again`],
//! [`super::aside`]). Told it as it stood, a worker machine's cell
//! that came to want a change had, as its first word, the head
//! an earlier asker's reading held, an hour and a half old, which
//! the branch had left forty minutes before: a cell acting on it
//! would have judged a commit the branch held no longer.
//!
//! So a unit held is marked as something comes to sense it, or one
//! above it, where nothing sensed it so narrowly until then
//! ([`lay`]): a sense that comes to stand, newly taken or taken up
//! again, or a worker machine's ask ([`Held::lay_asked`]). Every unit that rested is so marked
//! as a node starts ([`super::rest`]), since nothing read it while
//! no node ran. So is a unit the machine that made this one newly
//! says is shut to cells here ([`Tray::lay_shut`]): what is held of
//! it is no newer than that word, and a cell held looser than it
//! was shut at may hold a record of it still. While the mark stands, what the unit holds is told
//! to no sense newly taken, which awaits it ([`Record::taken`]), as
//! one does a unit told only to looser cells ([`super::fenced`]), and
//! to no worker machine ([`Held::told_beneath`]); a record that
//! stood before stands as it was told. The mark goes as a receptor
//! next says the unit ([`said_anew`]): each sense that awaits it is
//! told then how it stands, with nothing marked as changed, as a
//! sense newly taken of a unit something sensed is told at once;
//! each other is told what moved, where anything did, and nothing
//! where nothing did, so a record taken up again after a start, a
//! look or a roll is told nothing it wasn't told before; and a
//! worker machine is told it from that count on, moved or not. That
//! telling may wake a parked cell where the node's own word makes
//! it, as a move does: its cell was told nothing to go by as it
//! parked. Where a lane's word makes it, which wakes no cell, the
//! unit is held as one a lane alone said, and the node's own word
//! that next says the same wakes the cell.
//!
//! A unit is not marked where some sense or ask is of it, or of one
//! above it, that is no wider than the one that comes ([`read`]):
//! its receptor reads it each round as it will for the new one, so
//! it is as that round read it, which is all any cell that senses
//! it so is told. A second sense of a repository is so told at once
//! what the first was; a sense of one change beneath it, which is
//! read by its number from then on, waits for that reading. That
//! holds while a receptor makes its rounds. One that fails, or is
//! held back, leaves the tray as its last round read it, so a unit
//! is marked too once its receptor has let twice the time pass that
//! it took between its last two sayings of it, a minute at the
//! least ([`Said`]); the node marks it as it lets go of what no
//! receptor said within a day, which it does before each standing
//! and after each saying. A unit said once yet has no such time and
//! is not so marked, nor is one that ended, which no receptor says
//! again. A unit that holds a name
//! is read only for a sense or an ask of that very unit
//! ([`wanted`]), so one a sense above it alone is of is marked, and
//! what is told as its mark goes is told only to a sense of that
//! very unit.

use std::collections::{BTreeMap, BTreeSet};

use super::fenced::{Bound, Fences};
use super::found::wanted;
use super::machines::Machines;
use super::record::Record;
use super::whole::{Named, takes};
use super::{Held, Kept, Tray, asked::Asking};
use crate::sense::Unit;

/// When a receptor last said a unit, in milliseconds since the epoch,
/// and how long it took between that saying and the one before.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Said {
    pub(super) last: i64,
    every: Option<i64>,
}

impl Said {
    /// The least time between sayings a unit's receptor is held to,
    /// so two sayings close together, of a lane and of the node's own
    /// reader, don't mark it the moment a round is late.
    const EVERY_AT_LEAST: i64 = 60_000;

    /// Said first at `at`, or with nothing known of the saying before.
    pub(super) const fn once(last: i64) -> Self {
        Self { last, every: None }
    }

    /// Said at `now`, after `before` where it was said before.
    pub(super) fn after(before: Option<Self>, now: i64) -> Self {
        before.map_or(Self::once(now), |before| before.again(now))
    }

    /// Said again at `now`, the time since it was last said its time
    /// between sayings where that is any.
    pub(super) fn again(self, now: i64) -> Self {
        let since = now.saturating_sub(self.last);
        let every = if since > 0 { Some(since) } else { self.every };
        Self { last: now, every }
    }

    /// Whether at `now` its receptor has let twice its time between
    /// sayings pass since it last said it.
    pub(super) fn overdue(self, now: i64) -> bool {
        self.every.is_some_and(|every| {
            let bound = every.max(Self::EVERY_AT_LEAST).saturating_mul(2);
            now.saturating_sub(self.last) > bound
        })
    }
}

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

/// Whether `unit`, at or beneath `above`, is read as a sense of
/// `above` has it read: some sense of `records`, or some ask of
/// `others`, is of it or of one above it that is `above` or beneath
/// that. One wider than `above` doesn't count, since what its
/// reading says of `unit` is its reader's to choose.
fn read(
    records: &BTreeMap<(String, String), Record>,
    (workers, asking): (&Machines, &Asking),
    (above, unit): (&Unit, &Unit),
) -> bool {
    let within = |asked: &Unit| above.holds(asked) && asked.holds(unit);
    records.values().any(|record| record.senses_by(&within))
        || workers.units().any(within)
        || asking.senses_by(&within)
}

/// Marks each of `units` at or beneath `above` as lying unsensed
/// where nothing of `records` or of `others` has it read as a sense
/// of `above` does ([`read`]), as something comes to sense `above`:
/// asked before that is held, so what is found sensing a unit is
/// what kept it read until now. One that holds a name, as `named`
/// says, is read only for a sense or an ask of that very unit.
pub(super) fn lay(
    units: &mut BTreeMap<Unit, Kept>,
    records: &BTreeMap<(String, String), Record>,
    others: (&Machines, &Asking),
    above: &Unit,
    named: &dyn Fn(&Unit) -> bool,
) {
    let beneath = units.range_mut(above..);
    for (unit, kept) in beneath.take_while(|(unit, _)| above.holds(unit)) {
        let very = || named(unit) && wanted(records, others, unit, true);
        let sensed = || very() || (!named(unit) && read(records, others, (above, unit)));
        // One marked already stays so, and costs no look.
        kept.unsensed = kept.unsensed || !sensed();
    }
}

/// Takes the mark off `kept`, what is held of `unit`, where it bears
/// one, as a receptor says it again holding what it held: each of
/// `records` that senses it and was told nothing of it is told how
/// it stands `at` that time ([`Record::stood`]), at a count of its
/// own past `seq`, by a saying that may wake its cell where it
/// `rouses`. The unit is said anew at the count the last of them
/// took, or the next where none did, so a worker machine that asks
/// after an earlier one is told it. Of a unit that holds a name,
/// `whole`, only a record of that very unit is told. Where the
/// saying wakes no cell, as a lane's doesn't, and told a record, the
/// unit is held as one a lane alone said, for the node's own word to
/// wake by. The address of each cell so told.
///
/// Only a record whose cell is told as far as the unit is, by the
/// fence `fences` says it is held to, is told so; one held stricter
/// awaits the unit ([`super::fenced`]). Where the unit bears no mark
/// and this saying has it told further than `was`, how far it was
/// told before, each record it was kept from till now is told the
/// same way, and nothing else moves; where it is told as far as it
/// was, nothing does.
pub(super) fn said_anew(
    (records, fences): (&mut BTreeMap<(String, String), Record>, &Fences),
    (unit, kept): (&Unit, &mut Kept),
    was: Bound,
    (at, seq): (&str, &mut u64),
    (rouses, whole): (bool, bool),
) -> BTreeSet<String> {
    let (untold, mut fed) = (*seq, BTreeSet::new());
    if !kept.unsensed && was == kept.told_to {
        return fed;
    }
    for ((session, _), record) in records.iter_mut() {
        if whole && !record.names(unit) {
            continue;
        }
        if !fences.tells(session, kept.told_to) {
            record.kept_from(unit);
            continue;
        }
        let awaited = kept.unsensed || !fences.tells(session, was);
        if awaited && record.stood(unit, (&kept.fields, kept.ended), at, *seq + 1, rouses) {
            *seq += 1;
            fed.insert(record.cell.clone());
        }
    }
    if kept.unsensed {
        *seq += u64::from(*seq == untold);
        (kept.unsensed, kept.said_anew) = (false, *seq);
    }
    kept.lanes_alone |= !rouses && !fed.is_empty();
    fed
}

impl Held {
    /// Marks each unit held at or beneath one of `units` that nothing
    /// sensed so narrowly until now ([`lay`]), as a worker machine
    /// comes to ask of them and before its ask is kept, once what
    /// lapsed of the worker machines' asks is let go: an ask that
    /// lapsed keeps nothing read, while one that stands does, so a
    /// worker that asks again of what it asks of marks nothing. The
    /// marks stand though the ask is then refused, since each says
    /// what was so before it. Which holds a name is as `named` says.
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
    /// is told once. One that holds a name, as `named` says, is told
    /// only where it was asked of itself ([`takes`]): what another
    /// machine or a cell here named isn't this machine's to hear.
    pub(super) fn told_beneath(
        &self,
        asked: &[Unit],
        after: u64,
        named: Named<'_>,
    ) -> BTreeMap<u64, Told<'_>> {
        let mut told = BTreeMap::new();
        for above in asked {
            let beneath = self.units.range(above..);
            let beneath = beneath.take_while(|(unit, _)| above.holds(unit));
            let beneath = beneath.filter(|(unit, _)| takes(above, unit, named));
            told.extend(beneath.filter_map(|held| Some((held.1.told_after(after)?, held))));
        }
        told
    }
}

impl Tray {
    /// Marks each unit held at or beneath one of `shut` as lying
    /// unsensed, as the machine that made this one says it is shut
    /// to cells here: what is held of it is no newer than that word,
    /// so a cell that comes to sense one is told nothing of it until
    /// that machine tells it again. What is held of it stays, since
    /// a cell held looser than it was shut at may sense it still:
    /// that cell's record stands as it was told, and that machine's
    /// next line tells it only what moved. A unit let go of would
    /// have that line read as its first word, each field of it
    /// moved, and so told again to a cell that held it all along.
    /// One that rested and is yet to be judged bears the mark as it
    /// is.
    pub(in crate::node) fn lay_shut(&self, shut: &[Unit]) {
        let mut held = self.lock();
        for above in shut {
            let beneath = held.units.range_mut(above..);
            for (_, kept) in beneath.take_while(|(unit, _)| above.holds(unit)) {
                kept.unsensed = true;
            }
        }
    }
}

/// A unit held and what is held of it, as a worker machine is told it.
pub(super) type Told<'a> = (&'a Unit, &'a Kept);
