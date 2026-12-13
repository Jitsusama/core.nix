//! How a test holds a memory store's reads of its messages, fails
//! one, and counts them: every read held, or one message's alone,
//! each telling its id as it begins, with how many were at a read at
//! once. A node that reads its store by several readers is held to
//! their count here, by what waits and not by a clock.

use std::collections::BTreeSet;
use std::sync::mpsc::Sender;
use std::sync::{Arc, Condvar, Mutex, PoisonError};

use serde_json::Value;

use super::{Gate, Memory, ReadsHeld};

/// What a store's reads of messages wait on and tell, where a test
/// asked.
#[derive(Default)]
pub(super) struct Reads {
    /// Where every read waits, as at a disk too busy to open a file.
    all: Option<Arc<Gate>>,
    /// The one message whose read waits, and where.
    one: Option<(String, Arc<Gate>)>,
    /// What each read tells its message's id, as it begins.
    begun: Option<Sender<String>>,
    /// The messages whose read fails, as a file a disk refuses does.
    lost: BTreeSet<String>,
    /// How many reads are under way.
    now: usize,
    /// The most that were under way at once.
    most: usize,
}

/// A gate, shut.
fn shut() -> Arc<Gate> {
    Arc::new(Gate {
        shut: Mutex::new(true),
        opened: Condvar::new(),
    })
}

impl Memory {
    /// Holds every read of a message, as a disk too busy to open a file
    /// would, until what this answers is dropped. Nothing else waits.
    #[must_use]
    pub fn hold_reads(&self) -> ReadsHeld {
        let gate = shut();
        self.held().reads.all = Some(Arc::clone(&gate));
        ReadsHeld(gate)
    }

    /// Holds the read of the message `id` alone until what this
    /// answers is dropped: every other message is read as it is asked.
    /// One message is held so at a time, the last asked: asked of
    /// another, a read of the first that begins after waits for none.
    #[must_use]
    pub fn hold_read_of(&self, id: &str) -> ReadsHeld {
        let gate = shut();
        self.held().reads.one = Some((id.to_owned(), Arc::clone(&gate)));
        ReadsHeld(gate)
    }

    /// Tells `begun` the id of each message as its read begins, held or
    /// not, from here on.
    pub fn tell_reads(&self, begun: Sender<String>) {
        self.held().reads.begun = Some(begun);
    }

    /// Has the read of the message `id` fail from here on, as a file a
    /// disk refuses does: it is listed still, and read as held by none.
    pub fn lose_read_of(&self, id: &str) {
        self.held().reads.lost.insert(id.to_owned());
    }

    /// The most reads of a message that were under way at once.
    pub fn most_reads_at_once(&self) -> usize {
        self.held().reads.most
    }

    /// The message `id`, read as [`super::Store::message`] reads it.
    /// It waits with the store let go, so only reads wait.
    pub(super) fn read(&self, id: &str) -> Option<Value> {
        let (gates, begun) = {
            let mut held = self.held();
            let reads = &mut held.reads;
            reads.now += 1;
            reads.most = reads.most.max(reads.now);
            let one = reads.one.as_ref().filter(|(held, _)| held == id);
            let gates = [reads.all.clone(), one.map(|(_, gate)| Arc::clone(gate))];
            (gates, reads.begun.clone())
        };
        if let Some(begun) = begun {
            // A test no longer counting reads has let them go.
            let _ = begun.send(id.to_owned());
        }
        for gate in gates.into_iter().flatten() {
            let shut = gate.shut.lock().unwrap_or_else(PoisonError::into_inner);
            drop(
                gate.opened
                    .wait_while(shut, |shut| *shut)
                    .unwrap_or_else(PoisonError::into_inner),
            );
        }
        let mut held = self.held();
        held.reads.now -= 1;
        held.messages_read += 1;
        if held.reads.lost.contains(id) {
            return None;
        }
        held.messages.get(id).cloned()
    }
}
