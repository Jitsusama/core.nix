//! Whether one session asked the start that began another, as the
//! book's lines say it.

use crate::node::starts::Starts;

/// What the book says of whether a session asked the start that
/// began another ([`Starts::began_by`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Began {
    /// The book holds a start that began it, and each one it
    /// holds says that session asked it.
    ByIt,
    /// A start that began it says another session asked it.
    ByAnother,
    /// The book holds no start that began it, or holds one that
    /// says no asking session and none that says another.
    NotKnown,
}

impl Starts {
    /// Whether the session `asker`, as the machine `from` says
    /// it, asked the start that began the session `begun`.
    #[must_use]
    pub fn began_by(&self, (from, asker): (Option<&str>, &str), begun: &str) -> Began {
        let _ = (self, from, asker, begun);
        todo!()
    }
}
