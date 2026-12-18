//! What the sessions of a machine want to sense and are refused,
//! counted by source and by field, said to whoever asks what may be
//! sensed there.
//!
//! Nothing is counted yet: this is what the tests of the count are
//! written against, and the count itself comes with the change they
//! pin.

use serde_json::Value;

use super::Open;

/// How many sources are said at the most: those most sessions want,
/// then as their names sort.
pub const MOST_SOURCES: usize = 16;

/// How many fields of one source are said at the most: those most
/// senses name, then as their names sort.
pub const MOST_FIELDS: usize = 16;

/// One sense that stands refused, as the node holds it.
#[derive(Debug, Clone, Copy)]
pub struct Refusal<'a> {
    /// The session it is held of.
    pub session: &'a str,
    /// What the sense said.
    pub said: &'a str,
    /// Whether its unit is shut to that session.
    pub shut: bool,
    /// Whether that session is strictly fenced, or its fence can't be
    /// told.
    pub strict: bool,
}

/// What is wanted and refused among `refused` under the table `open`:
/// each source by name with its `sessions`, `shut`, `unshaped` and
/// `fields`. None where nothing is counted.
#[must_use]
pub fn unmet<'a>(_refused: impl IntoIterator<Item = Refusal<'a>>, _open: &Open) -> Option<Value> {
    todo!()
}
