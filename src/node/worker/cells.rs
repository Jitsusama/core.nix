//! The cells a worker's session reads of its own machine, where it can't
//! open the node's socket: the node's records of the sessions here and of
//! this machine alone, and only for a process in a hold the node keeps
//! (ISXEG8, 2 December).

use serde_json::Value;

use super::super::Shared;
use super::{Reply, Said, own};
use crate::daemon::Holds as _;
use crate::store::Store;

/// The cells of this machine alone, read for process `pid`, which runs
/// in a hold the node keeps here, its ask naming nothing as `named`. The
/// log says which hold read them, never what they held.
pub(super) fn here<S: Store>(
    shared: &Shared<S>,
    pid: i32,
    named: &serde_json::Map<String, Value>,
) -> Reply {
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
    let sessions = records("session", "machine");
    let machines = records("machine", "name");
    said!(
        "the worker's session in {held} read this machine's cells: {} sessions",
        sessions.len()
    );
    Ok(Said::Cells {
        realm: shared.realm.clone(),
        sessions,
        machines,
    })
}
