//! What the end of a link asks to lend a model call to the machine
//! beside that dialled it.

use serde::{Deserialize, Serialize};

/// Lend a model call to `from`, a machine beside this one, from what
/// this machine was handed to lend itself, as the end of a link
/// `from` dialled asks for it: answered as a `Lend` is, a
/// [`crate::lend::Lent`] a line with no reply first, until it ends.
/// Only a link's end is to say it, and a node takes it only from an
/// asker that speaks for a link; any other is refused in its first
/// line. A node built before it answers one line that is no `Lent`,
/// which the end tells the other machine as a refusal.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LendBeside {
    /// The machine the link's key or line proved the other end to
    /// be, which borrows it.
    pub from: String,
    /// What it asks.
    pub lend: crate::lend::Lend,
}
