//! The carries a machine's node kept as failed and never said it
//! told of, as its record of carries reads them.

use std::collections::HashMap;
use std::io;
use std::path::Path;

use serde_json::Value;

use super::lines::lines_kept;
use super::{ASKED, FAILED, HELD, Kept, PACED, TOLD, WHY, carries};

/// A carry this machine's node kept as failed, with why, and never
/// said it told of.
#[derive(Debug, Clone, PartialEq)]
pub struct Untold {
    /// The carry, as [`super::read`] reads it: the step it failed at with it.
    pub carry: Kept,
    /// When the node said it kept the failure, as its line says.
    pub said: String,
    /// Why the step failed, as the node kept it.
    pub why: String,
    /// Who asked the carry, as the node kept its judgement of them,
    /// word for word as the line holds it; none where it kept none.
    pub asked: Option<Value>,
    /// Whether it was told of and is owed a start here that the
    /// person's stop of agents' starts refused ([`super::held_back`]).
    pub held: bool,
    /// When there is room for the start it is owed here, where it
    /// was told of and the limits pacing agents refused that start
    /// ([`super::paced_back`]): none where they refused none. A line
    /// whose time doesn't read says there is room already, so its
    /// session is asked at the next look rather than left closed.
    pub paced: Option<jiff::Timestamp>,
}

/// The carries `file` keeps, ordered since `since`, that this
/// machine's node kept as failed with why ([`super::failure`]) and of which
/// no line says it told ([`super::told_failed`]), newest first: what a node
/// stopped between keeping a failure and telling of it leaves, and
/// what one still doing its part of a failed carry holds meanwhile.
/// One told of and then kept as owed a start here
/// ([`super::held_back`], [`super::paced_back`]) is among them again,
/// marked by the newer of the two, until a line says it was told
/// once more.
///
/// # Errors
///
/// When the file is there but can't be read.
pub fn untold(file: &Path, since: jiff::Timestamp) -> io::Result<Vec<Untold>> {
    let lines = lines_kept(file)?;
    let owed = owed(&lines);
    Ok(carries(lines, since)
        .into_iter()
        .filter_map(|carry| {
            let failed = owed.get(&carry.id)?.clone();
            Some(Untold {
                carry,
                said: failed.said,
                why: failed.why,
                asked: failed.asked,
                held: failed.held,
                paced: failed.paced,
            })
        })
        .collect())
}

/// By a carry's id, what the node's own lines among `lines` keep of
/// each failure no line says it told of since, and of each told of
/// and then kept as owed a start here: what [`untold`] reads its
/// carries by, and what a trim keeps a carry for.
pub(super) fn owed(lines: &[Value]) -> HashMap<String, Failed> {
    let own = |line: &&Value| line.get("session").is_none();
    // In the file's order: a failure kept after a telling is owed one
    // of its own, as when the machine a carry went to answers later
    // that nothing began there.
    let mut owed: HashMap<String, Failed> = HashMap::new();
    // The last failure kept of each, told of or not, which one held
    // back since is owed by.
    let mut failures: HashMap<String, Failed> = HashMap::new();
    for line in lines.iter().filter(own) {
        if let Some(told) = line.get(TOLD).and_then(Value::as_str) {
            owed.remove(told);
        }
        let held = line.get(HELD).and_then(Value::as_str);
        if let Some((id, failed)) = held.and_then(|id| Some((id, failures.get(id)?))) {
            let held = Failed {
                held: true,
                paced: None,
                ..failed.clone()
            };
            owed.insert(id.to_owned(), held);
        }
        let paced = line.get(PACED).and_then(Value::as_str);
        if let Some((id, failed)) = paced.and_then(|id| Some((id, failures.get(id)?))) {
            let room = line.get("room").and_then(Value::as_str);
            let room = room.and_then(|room| room.parse().ok());
            let room = room.unwrap_or(jiff::Timestamp::MIN);
            let paced = Failed {
                held: false,
                paced: Some(room),
                ..failed.clone()
            };
            owed.insert(id.to_owned(), paced);
        }
        let failed = line.get(FAILED).and_then(Value::as_str);
        let why = line.get(WHY).and_then(Value::as_str);
        if let (Some(id), Some(why)) = (failed, why) {
            let said = line.get("said").and_then(Value::as_str).unwrap_or_default();
            let failed = Failed {
                said: said.to_owned(),
                why: why.to_owned(),
                asked: line.get(ASKED).cloned(),
                held: false,
                paced: None,
            };
            failures.insert(id.to_owned(), failed.clone());
            owed.insert(id.to_owned(), failed);
        }
    }
    owed
}

/// What a failure's line keeps for [`untold`], with what a line kept
/// since says of the start it is owed.
#[derive(Clone)]
pub(super) struct Failed {
    /// When the node said it kept the failure.
    said: String,
    /// Why the step failed.
    why: String,
    /// Who asked the carry, as the line holds it.
    asked: Option<Value>,
    /// Whether a line since says the person's stop held its start
    /// back.
    held: bool,
    /// When the limits have room for its start, where a line since
    /// says they paced it.
    paced: Option<jiff::Timestamp>,
}
