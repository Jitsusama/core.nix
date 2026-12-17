//! A unit that holds a name is held whole: it lies beneath no unit
//! but itself, whatever its path opens with. So a sense or a worker
//! machine's ask of a unit above it is told nothing of it, and its
//! move is no move beneath them. Each road that weighs a held unit
//! against what is above it asks here, so none judges by the path
//! alone.

use std::collections::BTreeMap;

use super::Kept;
use crate::sense::{Sense, Unit};

/// What says whether a unit holds a name, by the person's table.
pub(super) type Named<'a> = &'a dyn Fn(&Unit) -> bool;

/// Whether what is of `above` takes `unit`: `above` itself, or a unit
/// beneath it that holds no name.
pub(super) fn takes(above: &Unit, unit: &Unit, named: Named<'_>) -> bool {
    above == unit || (above.holds(unit) && !named(unit))
}

/// The units a tray holds, with what says which of them hold a name:
/// what a record that waited is weighed against as its sense is taken
/// again.
#[derive(Clone, Copy)]
pub(super) struct Beneath<'a> {
    /// Each unit held.
    pub(super) units: &'a BTreeMap<Unit, Kept>,
    /// Whether a unit holds a name.
    named: Named<'a>,
}

impl<'a> Beneath<'a> {
    /// `units` as a tray holds them, `named` saying which hold a name.
    pub(super) fn of(units: &'a BTreeMap<Unit, Kept>, named: Named<'a>) -> Self {
        Self { units, named }
    }

    /// Whether `sense` takes `unit` ([`takes`]).
    pub(super) fn tells(self, sense: &Sense, unit: &Unit) -> bool {
        takes(sense.unit(), unit, self.named)
    }

    /// Whether a unit `sense` takes moved after the count `since`.
    pub(super) fn moved(self, sense: &Sense, since: u64) -> bool {
        let moved = |(unit, kept): (&Unit, &Kept)| kept.moved > since && self.tells(sense, unit);
        self.units.iter().any(moved)
    }
}
