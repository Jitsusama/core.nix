//! Who asked a carry this node orders under its own name, and the
//! word the line kept of that carry says it under.
//!
//! Such a carry is ordered by the node, `node@<machine>`, and by no
//! cell: whoever asked it orders nothing, so the kept line names it
//! apart from who ordered, a program by the unit it runs in under
//! `askedBy` and the cell that started the lane carried under
//! `askedByStarter`. Each line says one of the two and never both,
//! so a reader of `askedBy` takes no cell for a unit.

use serde_json::{Value, json};

/// Who asked a carry this node orders under its own name.
#[derive(Clone, Copy)]
pub(in crate::node) enum AskedBy<'a> {
    /// A program, by the unit it runs in.
    Unit {
        /// The machine it runs on.
        machine: &'a str,
        /// The unit it runs in there.
        unit: &'a str,
    },
    /// The cell that started the lane carried.
    Starter {
        /// The machine it asks from.
        machine: &'a str,
        /// The cell's address.
        cell: &'a str,
    },
}

impl AskedBy<'_> {
    /// The word a kept line says this under, and what it says.
    pub(super) fn kept(self) -> (&'static str, Value) {
        match self {
            Self::Unit { machine, unit } => {
                ("askedBy", json!({ "machine": machine, "unit": unit }))
            }
            Self::Starter { machine, cell } => (
                "askedByStarter",
                json!({ "machine": machine, "cell": cell }),
            ),
        }
    }
}
