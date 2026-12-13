//! Which machine this portal's node runs on, kept for the window.
//! A picture crosses only to a cell on another machine, and the
//! window tells one by its record's machine not being this one
//! (pasting.rs). The node is asked which this is on a thread of its
//! own, so a node slow to answer holds no key back, and the name is
//! kept once said: a node's machine is the same for as long as a
//! portal runs. So is a node's refusal to list its machines, which
//! is told from one that hasn't said yet: the first never will.

use std::sync::{Arc, OnceLock};
use std::thread;
use std::time::Duration;

use terminal_kit::layout::one_line;

use crate::node::machine::Here as Machine;
use crate::node::{self, Node};

/// How long to wait before asking a node that gave no answer again.
pub const AGAIN: Duration = Duration::from_secs(2);

/// What a window knows of the machine its node runs on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Known<'a> {
    /// Its name, on one line as a cell's machine is read.
    Named(&'a str),
    /// The node refused to list its machines, and is asked no more.
    Unlisted,
    /// The node hasn't said yet.
    Unsaid,
}

/// A machine's name as a window keeps it: on one line and trimmed,
/// as a cell's machine is read, so the two are compared alike.
fn laid(name: &str) -> String {
    one_line(name).trim().to_owned()
}

/// The name of the machine a window's node runs on, once the node
/// has said it, or that it never will.
#[derive(Clone, Debug, Default)]
pub struct Here(Arc<OnceLock<Option<String>>>);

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
                    // Only this thread sets it.
                    Ok(Machine::Named(name)) => {
                        let _ = kept.set(Some(laid(&name)));
                        return;
                    }
                    Ok(Machine::Unlisted) => {
                        let _ = kept.set(None);
                        return;
                    }
                    Ok(Machine::Unmeasured) | Err(_) => {}
                }
                drop(kept);
                thread::sleep(again);
            }
        });
        here
    }

    /// A node's machine already known by `name`, as a test says it:
    /// laid as the node's own word is, so a case stands on the name
    /// a window would keep and not on one no node's answer leaves.
    #[must_use]
    pub fn named(name: &str) -> Self {
        let here = Self::default();
        // Nothing else has set one just made.
        let _ = here.0.set(Some(laid(name)));
        here
    }

    /// A node that refused to list its machines, as a test says it.
    #[must_use]
    pub fn unlisted() -> Self {
        let here = Self::default();
        // Nothing else has set one just made.
        let _ = here.0.set(None);
        here
    }

    /// What the node has said of its machine so far.
    #[must_use]
    pub fn known(&self) -> Known<'_> {
        match self.0.get() {
            Some(Some(name)) => Known::Named(name),
            Some(None) => Known::Unlisted,
            None => Known::Unsaid,
        }
    }
}
