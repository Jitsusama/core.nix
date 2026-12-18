//! The gate a test shuts on a memory store's reads of one kind, so
//! each waits as a slow disk's read would until the test lets it go;
//! and how a test has its own thread's reads pass every gate, where
//! that thread is its node's too.

use std::cell::Cell;
use std::sync::{Arc, Condvar, Mutex, PoisonError};

thread_local! {
    /// Whether the reads this thread makes pass every gate, shut or
    /// not.
    static PASSES: Cell<bool> = const { Cell::new(false) };
}

impl super::Memory {
    /// Has the reads the calling thread makes from here on pass
    /// whatever holds a store's reads, each still told as it begins.
    /// A test's thread is its node's own, and a read the node makes
    /// on it, held, holds the test and all the node does there with
    /// it: so a test that holds a read the node makes away from its
    /// thread, and judges what the node's thread does meanwhile,
    /// asks this first.
    pub fn pass_reads_here() {
        PASSES.set(true);
    }
}

/// Shut while a test holds a store's reads, opened when it lets them go.
#[derive(Default)]
pub(super) struct Gate {
    pub(super) shut: Mutex<bool>,
    pub(super) opened: Condvar,
}

impl Gate {
    /// Tells `begun` a read begins, then waits there until the gate is
    /// opened, if one is given: a gate taken from the store, so only the
    /// read waits, not the store. A read of a thread whose reads pass
    /// ([`super::Memory::pass_reads_here`]) is told and doesn't wait.
    pub(super) fn pass(gate: Option<(Arc<Self>, std::sync::mpsc::Sender<()>)>) {
        if let Some((gate, begun)) = gate {
            // A test no longer counting reads has let them go.
            let _ = begun.send(());
            gate.wait();
        }
    }

    /// Waits here until the gate is opened, unless the calling
    /// thread's reads pass ([`super::Memory::pass_reads_here`]).
    pub(super) fn wait(&self) {
        if PASSES.get() {
            return;
        }
        let shut = self.shut.lock().unwrap_or_else(PoisonError::into_inner);
        drop(
            self.opened
                .wait_while(shut, |shut| *shut)
                .unwrap_or_else(PoisonError::into_inner),
        );
    }
}
