//! A machine's, a receptor's or a builder's record made its cell, of
//! itself alone ([`RecordOf::cell`]). Each such record makes one cell
//! and the mycelium reads no more of it than that cell says, but its
//! key and when it was heard: so two records that make the same cell
//! make the same mycelium, whatever else either says.

use std::collections::HashMap;

use serde_json::Value;

use super::super::Builds;
use super::{Cell, Is, MACHINES, bare, machine_cell, receptor_cell};

/// The kinds of record that each make a cell of themselves alone.
#[derive(Clone, Copy)]
pub(crate) enum RecordOf {
    /// A machine's.
    Machine,
    /// A receptor's.
    Receptor,
    /// A builder's.
    Builder,
}

impl RecordOf {
    /// The cell `record`, one of this kind, makes of itself alone: a
    /// machine's as one that holds no session, and none for a
    /// receptor's or a builder's that makes none.
    pub(crate) fn cell(self, record: &Value) -> Option<Cell> {
        match self {
            Self::Machine => Some(machine_cell(record, &HashMap::new())),
            Self::Receptor => receptor_cell::cell(record),
            Self::Builder => builder_cell(record),
        }
    }
}

/// A builder record as a cell, or none for one without a name.
pub(super) fn builder_cell(builder: &Value) -> Option<Cell> {
    let name = builder["name"].as_str().filter(|name| !name.is_empty())?;
    let words = |field: &str| -> Vec<String> {
        builder[field]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .map(str::to_owned)
            .collect()
    };
    Some(Cell {
        title: Some("builder".to_owned()),
        state: builder["state"].as_str().map(str::to_owned),
        builds: Some(Box::new(Builds {
            systems: words("systems"),
            jobs: builder["jobs"].as_u64().unwrap_or_default(),
            lines: words("lines"),
            lent: builder["lent"].as_bool().unwrap_or_default(),
            said: builder["said"].as_str().map(str::to_owned),
        })),
        networks: vec![MACHINES.to_owned()],
        ..bare(name.to_owned(), Is::Builder)
    })
}
