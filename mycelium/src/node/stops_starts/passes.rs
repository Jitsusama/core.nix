//! The machines an armed node's look reads past. A stand-in the
//! cases are red on: what a look passes, and what its line says of
//! them, come with the change.

use std::collections::BTreeMap;

use serde::Serialize;

use super::armed::May;
use crate::balance::Reading;
use crate::facts;
use crate::record::Session;

/// Why a look passes a machine.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub(super) enum Why {
    /// It is the node's own.
    Own,
    /// Root's file doesn't name it.
    Unarmed,
}

/// A machine a look passed to name another, as its kept line says
/// it.
#[derive(Debug, PartialEq, Eq, Serialize)]
pub(super) struct Passed {
    /// The machine.
    machine: String,
    /// Why the node may never let it go.
    why: Why,
}

/// The machines a look passes, each with why, by name.
pub(super) type Passes = BTreeMap<String, Why>;

/// The machines the look of the node on `own` passes among
/// `machines`.
pub(super) fn of(own: &str, machines: &[facts::Machine], may: &May) -> Passes {
    let _ = (own, machines, may);
    todo!("what a look passes comes with the change")
}

/// The realm's balance read past each of `past`, with what a
/// look's line says of those it passed.
pub(super) fn read(
    machines: &[facts::Machine],
    sessions: &[Session],
    now: jiff::Timestamp,
    past: &Passes,
) -> (Reading, Vec<Passed>, usize) {
    let _ = (machines, sessions, now, past);
    todo!("a look's reading past them comes with the change")
}

/// Those of `past` that `reading` says stood before the machine it
/// names, each with why.
pub(super) fn said(past: &Passes, reading: &Reading) -> (Vec<Passed>, usize) {
    let _ = (past, reading);
    todo!("what a look's line says of them comes with the change")
}
