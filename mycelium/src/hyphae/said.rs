//! The word a person is told for one a quest's record keeps. A record
//! keeps the words it was written with, `driving` and `concluded`
//! among them, since readers across the repository read them; the hypha
//! tool says the mycelium's in their place, `apical` and `autolysed`,
//! and so does a list a person reads at a terminal. The pairs are
//! `said.json` beside this file, this crate's own copy of the pairs
//! the harness's hypha tool says by, since neither's build can read the
//! other's folder; a case holds this copy whole, pair by pair. A
//! program that reads through a pipe or asks for JSON gets the
//! record's words, never these.

use std::sync::LazyLock;

use serde_json::Value;

/// The pairs, by a record's field and then by the word it keeps; null
/// if the copy were ever not JSON, which says every word as written.
static PAIRS: LazyLock<Value> =
    LazyLock::new(|| serde_json::from_str(include_str!("said.json")).unwrap_or(Value::Null));

/// The word said for `kept`, which a record keeps under `field`
/// (`kind`, `priority`, `status` or a document's `stage`): its pair's,
/// and `kept` as it is written where the pairs hold none for it.
#[must_use]
pub fn said<'word>(field: &str, kept: &'word str) -> &'word str {
    PAIRS[field][kept].as_str().unwrap_or(kept)
}
