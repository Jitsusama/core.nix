//! How far what a unit holds is told, by fence, where the machine
//! that made this one read it: the fence its line was asked for,
//! kept beside what the unit holds, and which cells are told it.
//!
//! A machine that reads its maker asks it of each unit at one fence,
//! the strictest of the cells here that sense the unit as the ask is
//! made ([`crate::node::maker_reads`]). The maker judges the unit by
//! that fence, and an ask stands until it is made again. So what an
//! ask brought says nothing of a cell held stricter than it was
//! asked for: one that came to sense the unit since, or one that
//! senses a unit above it which the maker shut to it. Told such a
//! line, that cell would read what its maker keeps to looser cells.
//!
//! So what a unit holds bears how far it is told ([`Kept::told_to`]):
//! no bound where a reading made on this machine said it, whose
//! cells the table here judged as their senses were taken, and else
//! the fence its maker was asked of it for. A cell held stricter is
//! told nothing of the unit, as its sense is taken or as the unit
//! moves: its sense awaits the unit, as it awaits one that lay
//! unsensed ([`super::unsensed`]), and is told how it stands once a
//! line its cell may be told says it, moved or not. That line is its
//! maker's answer to an ask at the cell's fence or a stricter one,
//! which the node makes as the fence a unit is sensed at moves, or
//! a reading made here.
//!
//! A line may say only some of what its unit holds, the rest
//! standing as it was said before, so the bound is of all the unit
//! holds and never looser than the line that said any part of it
//! ([`Line::leaves`]).
//!
//! Every doubt tells the stricter. A line beneath no unit its ask
//! named was asked for no cell that can be said, so it is told as
//! one asked for an unfenced cell, and a cell the tray was told no
//! fence of is held as strictly fenced. The bound is kept in memory
//! alone: a unit that rested lies unsensed, told to no sense until
//! a line says it again, and bears what that line gives it; where
//! that line says only some of what rested, the rest is judged as
//! the line is.

use std::collections::BTreeMap;

use super::Kept;
use super::found::Sayer;
use crate::declared::Kind;
use crate::node::sensing::Cell;
use crate::sense::Unit;
use crate::sense::changes::Fields;

/// How far what a unit holds is told: to cells held no stricter than
/// this fence, and to every cell that senses it where none.
pub(super) type Bound = Option<Kind>;

/// Each unit the machine that made this one answered an ask of, with
/// the fence it was asked for.
pub(super) type Answered = [(Unit, Kind)];

/// `asked`, the fence each unit of an ask was asked for by the unit as
/// written, less those its answer said are shut, as the units they
/// are: one that reads as no unit holds no line.
pub(super) fn answered(asked: &BTreeMap<String, Kind>) -> Vec<(Unit, Kind)> {
    let read = |(unit, fence): (&String, &Kind)| Some((Unit::parse(unit).ok()?, *fence));
    asked.iter().filter_map(read).collect()
}

impl Sayer<'_> {
    /// How far a line this one says of `unit` is told: with no bound
    /// where it is a reading made on this machine; else to the
    /// strictest fence a unit that holds it was asked for, which its
    /// maker answered the whole of, and to an unfenced cell alone
    /// where none asked of holds it.
    fn tells_to(self, unit: &Unit) -> Bound {
        let Self::Maker(answered) = self else {
            return None;
        };
        let held = answered.iter().filter(|(above, _)| above.holds(unit));
        Some(held.map(|(_, fence)| *fence).max().unwrap_or(Kind::None))
    }
}

/// The looser of two bounds, none being no bound at all.
fn looser(one: Bound, other: Bound) -> Bound {
    Some(one?.max(other?))
}

/// The stricter of two bounds, none being no bound at all.
fn stricter(one: Bound, other: Bound) -> Bound {
    match (one, other) {
        (Some(one), Some(other)) => Some(one.min(other)),
        (one, other) => one.or(other),
    }
}

/// How far what a unit holds is told once a line told as far as
/// `said` says it, where what it held was told as far as `was`. A
/// line that says the `whole` of what the unit holds speaks for all
/// of it: `anew`, where any of it moved, it is the first word of
/// the unit or the unit lay unsensed, the line's bound is the unit's;
/// saying only what was held, it widens the bound, each field then
/// said by both. A line that says some of it leaves the rest as it
/// was said: the bound is the stricter of the two where the line is
/// taken anew, and as it was where the line moved nothing.
fn told_to(was: Bound, said: Bound, (whole, anew): (bool, bool)) -> Bound {
    match (whole, anew) {
        (true, true) => said,
        (true, false) => looser(was, said),
        (false, true) => stricter(was, said),
        (false, false) => was,
    }
}

/// How far a line is told and what it says of its unit, read as the
/// line is taken and before what the unit holds moves by it.
#[derive(Debug, Clone, Copy)]
pub(super) struct Line {
    /// How far what the unit held was told, with no bound where it
    /// held nothing.
    pub(super) was: Bound,
    /// How far the line itself is told.
    said: Bound,
    /// Whether it says every field the unit held.
    whole: bool,
}

impl Line {
    /// The line `by` says of `unit`, holding `said`, where the unit
    /// held what `was` is.
    pub(super) fn of(by: Sayer<'_>, unit: &Unit, was: Option<&Kept>, said: &Fields) -> Self {
        let says = |kept: &Kept| kept.fields.keys().all(|field| said.contains_key(field));
        Self {
            was: was.and_then(|kept| kept.told_to),
            said: by.tells_to(unit),
            whole: was.is_none_or(says),
        }
    }

    /// How far what the unit holds is told once the line is taken
    /// ([`told_to`]): `anew` or not, and as one that speaks for the
    /// unit only where it is `current`, no reading from a copy
    /// behind the one kept, which says nothing for what is held.
    pub(super) fn leaves(self, current: bool, anew: bool) -> Bound {
        told_to(self.was, self.said, (self.whole && current, anew))
    }
}

/// Whether a cell held to `fence` is told what a unit holds that is
/// told as far as `told_to`.
pub(super) fn tells(fence: Kind, told_to: Bound) -> bool {
    told_to.is_none_or(|most| fence <= most)
}

/// The fence each cell here is held to as its senses last stood, by
/// the session it is kept by.
#[derive(Default)]
pub(super) struct Fences(BTreeMap<String, Kind>);

impl Fences {
    /// Those of `cells`, each by its session.
    pub(super) fn of(cells: &BTreeMap<String, Cell>) -> Self {
        let held = |(session, cell): (&String, &Cell)| (session.clone(), cell.fence);
        Self(cells.iter().map(held).collect())
    }

    /// Whether the cell kept by `session` is told what a unit holds
    /// that is told as far as `told_to`: one no fence was told of is
    /// held as strictly fenced.
    pub(super) fn tells(&self, session: &str, told_to: Bound) -> bool {
        let fence = self.0.get(session).copied().unwrap_or(Kind::Strict);
        tells(fence, told_to)
    }
}
