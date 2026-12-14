//! The gate a test shuts on a memory store's reads of one kind, so
//! each waits as a slow disk's read would until the test lets it go.

use std::sync::{Arc, Condvar, Mutex, PoisonError};

/// Shut while a test holds a store's reads, opened when it lets them go.
#[derive(Default)]
pub(super) struct Gate {
    pub(super) shut: Mutex<bool>,
    pub(super) opened: Condvar,
}

impl Gate {
    /// Tells `begun` a read begins, then waits there until the gate is
    /// opened, if one is given: a gate taken from the store, so only the
    /// read waits, not the store.
    pub(super) fn pass(gate: Option<(Arc<Self>, std::sync::mpsc::Sender<()>)>) {
        if let Some((gate, begun)) = gate {
            // A test no longer counting reads has let them go.
            let _ = begun.send(());
            let shut = gate.shut.lock().unwrap_or_else(PoisonError::into_inner);
            drop(
                gate.opened
                    .wait_while(shut, |shut| *shut)
                    .unwrap_or_else(PoisonError::into_inner),
            );
        }
    }
}
