//! The cores a machine lends to work.

use crate::facts::Machine;

/// The cores work on `machine` may use: those it declares, else those
/// it shows.
pub(super) fn cores_of(machine: &Machine) -> Option<u32> {
    let declared = machine.declared.as_ref().and_then(|said| said.cores);
    declared.or(machine.cpu.cores)
}
