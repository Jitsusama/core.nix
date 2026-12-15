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

/// `why` a read of this machine's cells is refused for who asks it,
/// `asker`, said in the log as it is handed on. The log's words are
/// the node's own and fixed: they name no hold, no number and nothing
/// the asker said, so no asker writes the log by them, and each is
/// left unsaid for a minute once said ([`reads::told`]). A process
/// the node can't tell from one that took its number is said with
/// which way: no start of it was read as its connection was taken up,
/// as a node short of files reads of every asker, or one was and
/// another is read now, or none, as a number taken again reads.
fn refused(why: String, asker: Asker) -> String {
    let which = match (why == own::TAKEN, asker.1) {
        (false, _) => "",
        (true, None) => "; the node read no start of it as it took the connection up",
        (true, Some(_)) => {
            "; it began at another time than the process the node found as it took the \
             connection up, or its start isn't read now"
        }
    };
    reads::told(format!(
        "a read of this machine's cells was refused: {why}{which}"
    ));
    why
}

/// The cells of this machine alone, read for the process `asker`
/// names, which runs in a hold the node keeps here, its ask naming
/// nothing as `named`; and whether that hold reads the realm whole, on
/// a connection of its own, or why it doesn't. The hold is the asker's
/// only while it is still the process the node found at that number
/// as it took the connection up ([`own::asker_hold`]): a process's
/// number is taken again once it ends, and one that took a dead
/// asker's number below another hold would else be handed that hold's
/// own record whole. So a lane whose start the node's own read failed
/// at is refused too, and may ask again on a new connection, where a
/// node still short of files reads it no better. The log says which
/// hold read them, never what they held, and of a read refused for who
/// asks it that it was and why ([`refused`]).
pub(super) fn here<S: Store>(
    shared: &Shared<S>,
    asker: Asker,
    named: &serde_json::Map<String, Value>,
) -> Reply {
    if !named.is_empty() {
        return Err("a read of the cells names nothing".to_owned());
    }
    let held = own::asker_hold(&shared.held, asker, &shared.processes)
        .map_err(|why| refused(why, asker))?;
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
    // This machine's record as the node holds it, not as the kind
    // is served, which reads how each other machine's link fared
    // from files, for records this read keeps none of.
    let machines: Vec<Value> = (shared.machine_records().into_values())
        .filter(|record| here(record, "name"))
        .collect();
    reads::told(format!(
        "the worker's session in {held} read this machine's cells: {} sessions",
        sessions.len()
    ));
    // This read is answered, so it says why its hold reads no further
    // without what ends that line where a read is refused.
    let alone = (reads::reader(shared, asker).err()).map(|why| {
        why.strip_suffix(reads::STRICT_ENDS)
            .map_or(why.clone(), str::to_owned)
    });
    Ok(Said::Cells {
        realm: shared.realm.clone(),
        sessions,
        machines,
        whole: alone.is_none(),
        alone,
    })
}
