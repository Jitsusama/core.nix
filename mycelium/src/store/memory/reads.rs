//! How a test holds a memory store's reads of its messages, fails
//! one, and counts them: every read held, or one message's alone,
//! each telling its id as it begins, with how many were at a read at
//! once. A node that reads its store by several readers is held to
//! their count here, by what waits and not by a clock. And the two
//! asks a link's keep makes of the folders whole, its listing of the
//! messages held and its keeping of what is held back: the thread
//! each is made on is told, either fails outright where a test
//! asks, as one whose task is lost does, and either waits where a
//! test holds it.

use std::collections::BTreeSet;
use std::sync::mpsc::Sender;
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::thread::ThreadId;

use serde_json::Value;
use tokio::sync::mpsc::UnboundedSender;

use super::{Gate, Held, Memory, ReadsHeld};

/// An ask of the folders whole that a link's keep makes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Whole {
    /// The messages held, listed ([`super::Store::message_ids`]).
    Listed,
    /// What is held back from a machine, kept
    /// ([`super::Store::keep_held_back`]).
    KeptBack,
}

/// What one ask of the folders whole tells, and whether it fails.
#[derive(Default)]
struct Asked {
    /// What each is told the thread it is made on, as it begins.
    on: Option<UnboundedSender<ThreadId>>,
    /// Whether each fails outright, as one whose task is lost does.
    lost: bool,
    /// Where each waits, as at a disk slow to list a folder.
    gate: Option<Arc<Gate>>,
}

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
    /// What each listing of the messages held tells, and whether it
    /// fails.
    listed: Asked,
    /// What each keeping of what is held back tells, and whether it
    /// fails.
    kept_back: Asked,
}

impl Reads {
    fn asked(&mut self, whole: Whole) -> &mut Asked {
        match whole {
            Whole::Listed => &mut self.listed,
            Whole::KeptBack => &mut self.kept_back,
        }
    }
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

    /// Tells `told` the thread each listing of the messages held is
    /// made on, as it begins, from here on.
    pub fn tell_listings(&self, told: UnboundedSender<ThreadId>) {
        self.held().reads.listed.on = Some(told);
    }

    /// Tells `told` the thread each keeping of what is held back is
    /// made on, as it begins, from here on.
    pub fn tell_keeps_back(&self, told: UnboundedSender<ThreadId>) {
        self.held().reads.kept_back.on = Some(told);
    }

    /// Has each listing of the messages held fail outright from here
    /// on where `lost`, as one whose task is lost does, or be made
    /// again.
    pub fn lose_listings(&self, lost: bool) {
        self.held().reads.listed.lost = lost;
    }

    /// Has each keeping of what is held back fail outright from here
    /// on where `lost`, as one whose task is lost does, or be made
    /// again.
    pub fn lose_keeps_back(&self, lost: bool) {
        self.held().reads.kept_back.lost = lost;
    }

    /// Holds each listing of the messages held, as a disk slow to
    /// list a folder would, until what this answers is dropped: it
    /// waits told and with the store let go, so nothing else waits.
    /// One made on a thread whose reads pass
    /// ([`Self::pass_reads_here`]) waits for none.
    #[must_use]
    pub fn hold_listings(&self) -> ReadsHeld {
        let gate = shut();
        self.held().reads.listed.gate = Some(Arc::clone(&gate));
        ReadsHeld(gate)
    }

    /// Holds each keeping of what is held back, as a disk slow to
    /// list a folder would, until what this answers is dropped: it
    /// waits told and with the store let go, so nothing else waits.
    /// One made on a thread whose reads pass
    /// ([`Self::pass_reads_here`]) waits for none.
    #[must_use]
    pub fn hold_keeps_back(&self) -> ReadsHeld {
        let gate = shut();
        self.held().reads.kept_back.gate = Some(Arc::clone(&gate));
        ReadsHeld(gate)
    }

    /// The store, held for the ask `whole`, which is told the thread
    /// it is made on first, fails there where a test asked, and
    /// waits there where a test holds it.
    pub(super) fn asked(&self, whole: Whole) -> MutexGuard<'_, Held> {
        let (on, lost, gate) = {
            let mut held = self.held();
            let asked = held.reads.asked(whole);
            (asked.on.clone(), asked.lost, asked.gate.clone())
        };
        if let Some(on) = on {
            // A test no longer hearing them has let them go.
            let _ = on.send(std::thread::current().id());
        }
        assert!(
            !lost,
            "a store's ask of the folders whole fails outright, as it was asked to: {whole:?}"
        );
        if let Some(gate) = gate {
            gate.wait();
        }
        self.held()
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
