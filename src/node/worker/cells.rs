//! The cells a worker's session reads of its own machine, where it can't
//! open the node's socket: the node's records of the sessions here and of
//! this machine alone, and only for a process in a hold the node keeps
//! (ISXEG8, 2 December). Another lane's record is cut to who and where
//! it is, never what it was told, said or holds (ISXEG8, 3 December): a
//! lane on a room shares the account with every other lane there.

use serde_json::Value;

use super::super::Shared;
use super::reads::{self, Asker};
use super::{Reply, Said, own};
use crate::daemon::Holds as _;
use crate::store::Store;

/// What a lane reads of another lane's record: who and where it is.
const ANOTHERS: [&str; 4] = ["address", "machine", "state", "title"];

/// `record`, a session's of this machine, whole where it is the reading
/// lane's own: the one whose presence says `wake`, the wake of the
/// reader's hold, which the worker stamps on every presence a lane in
/// that hold says here and takes from no lane's own word. Nothing else
/// a presence says makes it the reader's: the hold a presence names
/// (`heldAs`) is a link's word of another machine's session, taken out of
/// what a lane says here, so one that says it here was written past the
/// worker and proves nothing. Else the record is cut to [`ANOTHERS`],
/// the folder its presence says it works in, kept where a cell's is read,
/// and when it began, read from its id as a cell's is, never the id.
fn as_read_by(record: Value, wake: Option<&str>) -> Value {
    let says = record.pointer("/presence/wake").and_then(Value::as_str);
    if wake.is_some() && says == wake {
        return record;
    }
    let mut kept: serde_json::Map<String, Value> = ANOTHERS
        .iter()
        .filter_map(|field| Some(((*field).to_owned(), record.get(field)?.clone())))
        .collect();
    if let Some(cwd) = record.pointer("/presence/cwd") {
        kept.insert("presence".to_owned(), serde_json::json!({"cwd": cwd}));
    }
    if let Some(since) = record["id"].as_str().and_then(crate::networks::begun) {
        kept.insert("since".to_owned(), Value::String(since));
    }
    Value::Object(kept)
}

/// The cells of this machine alone, read for the process `asker`
/// names, which runs in a hold the node keeps here, its ask naming
/// nothing as `named`; and whether that hold reads the realm whole, on
/// a connection of its own, or why it doesn't. The hold is the asker's
/// only while it is still the process that connected
/// ([`own::asker_hold`]): a process's number is taken again once it
/// ends, and one that took a dead asker's number below another hold
/// would else be handed that hold's own record whole. The log says
/// which hold read them, never what they held.
pub(super) fn here<S: Store>(
    shared: &Shared<S>,
    asker: Asker,
    named: &serde_json::Map<String, Value>,
) -> Reply {
    if !named.is_empty() {
        return Err("a read of the cells names nothing".to_owned());
    }
    let held = own::asker_hold(&shared.held, asker, &shared.processes)?;
    let wake = crate::hold::wake(&shared.held, &held);
    let wake = wake.to_str();
    let here = |record: &Value, field: &str| record[field].as_str() == Some(&shared.machine);
    let records = |kind: &str, field: &str| -> Vec<Value> {
        let kept = shared.records(kind).unwrap_or_default();
        kept.values()
            .map(crate::daemon::Record::value)
            .filter(|record| here(record, field))
            .collect()
    };
    let sessions: Vec<Value> = records("session", "machine")
        .into_iter()
        .map(|record| as_read_by(record, wake))
        .collect();
    let machines = records("machine", "name");
    reads::told(format!(
        "the worker's session in {held} read this machine's cells: {} sessions",
        sessions.len()
    ));
    let alone = reads::reader(shared, asker).err();
    Ok(Said::Cells {
        realm: shared.realm.clone(),
        sessions,
        machines,
        whole: alone.is_none(),
        alone,
    })
}
