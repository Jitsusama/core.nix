//! A receptor's record made its cell ([`cell`]): its source, its
//! machine, how it stands and what it brought in, and what its node
//! counted of the cells it reads for.

use serde_json::Value;

use super::{Cell, Is, bare};
use crate::receptor::fed::{self, Counted, Fed};
use crate::receptor::{self, Counts, Source};

/// A receptor's record as a cell, named for its source and its machine,
/// or none for one naming no source a receptor senses, or no machine.
pub(super) fn cell(record: &Value) -> Option<Cell> {
    let source = Source::of(record["source"].as_str()?)?;
    let machine = record["machine"].as_str()?.to_owned();
    // A record is what its receptor wrote, which nothing vouches for, so
    // only a time is drawn as its since and only a state's word as its
    // state: nothing else a field holds reaches the map. Its machine and
    // its counts of cells are the node's own words, put there as the
    // node serves it.
    let since = record["since"]
        .as_str()
        .and_then(|said| said.parse::<jiff::Timestamp>().ok())
        .map(|at| at.to_string());
    let state = serde_json::from_value::<receptor::State>(record["state"].clone())
        .ok()
        .and_then(|state| serde_json::to_value(state).ok())
        .and_then(|word| word.as_str().map(str::to_owned));
    let name = format!("{}@{machine}", source.name());
    Some(Cell {
        title: Some(source.title().to_owned()),
        machine: Some(machine),
        since,
        state,
        counts: serde_json::from_value::<Counts>(record["counts"].clone()).ok(),
        wanted: record["wanted"].as_u64(),
        counted: counted(record),
        networks: vec![source.network()],
        ..bare(name, Is::Receptor)
    })
}

/// What a receptor's record says its node counted of the cells it
/// reads for, where it said any.
fn counted(record: &Value) -> Option<Box<Counted>> {
    let counted = Counted {
        sensed_by: record[fed::SENSED_BY].as_u64(),
        fed: serde_json::from_value::<Fed>(record[fed::FED].clone()).ok(),
    };
    (counted != Counted::default()).then(|| Box::new(counted))
}
