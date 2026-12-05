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
use crate::mesh::HELD_AS;
use crate::store::Store;

/// What a lane reads of another lane's record: who and where it is.
const ANOTHERS: [&str; 4] = ["address", "machine", "state", "title"];

/// `record`, a session's, whole where it is the reading lane's own, the
/// one whose presence says it runs in hold `held`, else cut to
/// [`ANOTHERS`] and the folder its presence says it works in.
fn as_read_by(record: Value, held: &str) -> Value {
    if record
        .pointer(&format!("/presence/{HELD_AS}"))
        .and_then(Value::as_str)
        == Some(held)
    {
        return record;
    }
    let mut kept: serde_json::Map<String, Value> = ANOTHERS
        .iter()
        .filter_map(|field| Some(((*field).to_owned(), record.get(field)?.clone())))
        .collect();
    if let Some(cwd) = record.pointer("/presence/cwd") {
        kept.insert("cwd".to_owned(), cwd.clone());
    }
    Value::Object(kept)
}

/// The cells of this machine alone, read for the process `asker`
/// names, which runs in a hold the node keeps here, its ask naming
/// nothing as `named`; and whether that hold reads the realm whole, on
/// a connection of its own, or why it doesn't. The log says which hold
/// read them, never what they held.
pub(super) fn here<S: Store>(
    shared: &Shared<S>,
    asker: Asker,
    named: &serde_json::Map<String, Value>,
) -> Reply {
    let (pid, _) = asker;
    if !named.is_empty() {
        return Err("a read of the cells names nothing".to_owned());
    }
    let held = own::hold_of(&shared.held, pid, &shared.processes)?;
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
        .map(|record| as_read_by(record, &held))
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
