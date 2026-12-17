//! The machines that take runs and no session: what says a machine
//! is one, and whether all that refuses on it is of that.
//!
//! A machine says it two ways. Its own record says what a session
//! started there would lack ([`lacked`]), which is a taint that
//! says never while the machine is up. And it declares a taint
//! under [`RUNS_ALONE`] that says never, as a machine told at its
//! making that it is for runs does from its first boot, before its
//! record says any lack. Either keeps every session off, a start,
//! a carry and an eased one alike, and neither says anything is
//! wrong with the machine: its cores carry runs, so a reading
//! weighs it among the machines that take work, it may be the one
//! to go, and its own node may ask for its stop.
//!
//! What this leaves as it was, known: a run the node itself places
//! is kept off a machine that declares [`RUNS_ALONE`], as by any
//! taint a machine declares ([`super::as_a_run_meets`]); only what
//! a record says is lacking is set aside for a run.

use super::{apart_from_its_lacks, lacked};
use crate::declared::{Effect, Taint};
use crate::facts::Machine;

/// The key a machine declares a taint under, saying never, where it
/// takes runs and no session by its own word.
const RUNS_ALONE: &str = "runs-alone";

/// Whether all that refuses on `machine` keeps sessions off it and
/// no run: what its own record says a session started there would
/// lack, a run being kept off by none of that
/// ([`super::as_a_run_meets`]), and the taint it declares under
/// [`RUNS_ALONE`]. So runs go there still, which what shows its
/// refusal says beside it. Not so of a machine that refuses for any
/// other reason too, a taint declared under a lack's key among
/// them, nor of one that refuses nothing.
#[must_use]
pub fn refuses_sessions_alone(machine: &Machine) -> bool {
    let apart = apart_from_its_lacks(machine);
    let refuses = |taint: &&Taint| taint.effect == Effect::Never;
    let (alone, other): (Vec<&Taint>, Vec<&Taint>) = (apart.iter())
        .filter(refuses)
        .partition(|taint| taint.key == RUNS_ALONE);
    other.is_empty() && (!alone.is_empty() || lacked(machine).next().is_some())
}
