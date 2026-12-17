//! The node's stop, as what it carries on meanwhile hears it: a flag
//! that what waits in the background reads, so it waits no longer
//! once the node has stopped.

use std::ops::Deref;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

/// The node's stop, as what it carries on meanwhile hears it.
#[derive(Default)]
pub(super) struct Stopped {
    /// Set once the node has stopped.
    ended: Arc<AtomicBool>,
}

/// Read and set as the flag that says the node has stopped, which
/// is all that most of what holds it asks of it.
impl Deref for Stopped {
    type Target = AtomicBool;

    fn deref(&self) -> &AtomicBool {
        &self.ended
    }
}

impl Stopped {
    /// The flag alone, for what runs apart from the node's tasks
    /// and reads no more of its stop than that it has stopped.
    pub(super) fn flag(&self) -> Arc<AtomicBool> {
        Arc::clone(&self.ended)
    }
}

/// Says the node has stopped as it drops: held by the node's loop,
/// so what it carries on hears it however the node ends.
pub(super) struct Stops(pub(super) Arc<Stopped>);

impl Drop for Stops {
    fn drop(&mut self) {
        self.0.ended.store(true, Ordering::Relaxed);
    }
}
