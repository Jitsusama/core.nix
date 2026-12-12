//! Which machine this portal's node runs on, kept for the window.
//! A picture crosses only to a cell on another machine, and the
//! window tells one by its record's machine not being this one
//! (pasting.rs). The node is asked which this is on a thread of its
//! own, so a node slow to answer holds no key back, and the name is
//! kept once said: a node's machine is the same for as long as a
//! portal runs.

use std::sync::{Arc, OnceLock};
use std::thread;
use std::time::Duration;

use crate::node::machine::Here as Machine;
use crate::node::{self, Node};

/// How long to wait before asking a node that gave no answer again.
pub const AGAIN: Duration = Duration::from_secs(2);

/// The name of the machine a window's node runs on, once the node
/// has said it.
#[derive(Clone, Debug, Default)]
pub struct Here(Arc<OnceLock<String>>);

impl Here {
    /// Asks `node` which machine it runs on, on a thread that asks
    /// again each `again` for as long as it gives no answer, or
    /// lists its machines with none marked its own yet, and
    /// something still holds this. It asks no more once the node
    /// has named it or refused the list.
    #[must_use]
    pub fn asked(node: Node, again: Duration) -> Self {
        let here = Self::default();
        let kept = Arc::downgrade(&here.0);
        thread::spawn(move || {
            loop {
                let said = node::machine::here(&node);
                // A window that has closed is told nothing.
                let Some(kept) = kept.upgrade() else { return };
                match said {
                    Ok(Machine::Named(name)) => {
                        // Only this thread sets it.
                        let _ = kept.set(name);
                        return;
                    }
                    Ok(Machine::Unlisted) => return,
                    Ok(Machine::Unmeasured) | Err(_) => {}
                }
                drop(kept);
                thread::sleep(again);
            }
        });
        here
    }

    /// A node's machine already known by `name`, as a test says it.
    #[must_use]
    pub fn named(name: &str) -> Self {
        let here = Self::default();
        // Nothing else has set one just made.
        let _ = here.0.set(name.to_owned());
        here
    }

    /// The machine's name, or none until the node has said it.
    #[must_use]
    pub fn name(&self) -> Option<&str> {
        self.0.get().map(String::as_str)
    }
}
