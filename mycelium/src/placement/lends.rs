//! The cores a machine lends to work.

use super::Load;
use crate::facts::Machine;

/// The cores work on `machine` may use: those it declares, else those
/// it shows.
pub(super) fn cores_of(machine: &Machine) -> Option<u32> {
    let declared = machine.declared.as_ref().and_then(|said| said.cores);
    declared.or(machine.cpu.cores)
}

/// The cores counted as taken on `machine` beside those of the runs
/// it says it has in hand, where a run that names cores is ranked and
/// counted: those of the runs placed there that it doesn't yet show,
/// as `load` has them, and those it keeps for its sessions. A machine
/// that declares the share of its cores it lends to runs while it
/// holds sessions ([`crate::declared::Lends`]) keeps the rest of them
/// while a session runs there, as `load` counts them, and none
/// otherwise. A session parked this boot may wake and no load counts
/// it, so a machine whose sessions are all parked is ranked as lending
/// all.
pub(super) fn counted(machine: &Machine, load: Load) -> u32 {
    let lends = (machine.declared.as_ref()).map(|said| said.lends_with_sessions);
    let kept = match (lends, cores_of(machine)) {
        (Some(lends), Some(cores)) if load.sessions > 0 => cores - lends.of(cores),
        _ => 0,
    };
    load.cores.saturating_add(kept)
}
