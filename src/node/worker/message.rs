//! A worker's message, written again by the node before it is kept:
//! only the fields the mesh reads, each judged, so a session says
//! nothing beyond its reach and nothing as another.

use serde_json::{Value, json};

use super::{Holding, SENT_WITHIN};
use crate::mesh;

/// The mesh's id `id` in its parts, when it is of the mesh's shape
/// `<millis>-<from>-<pid>-<tail>`: its time, its sender and its process.
pub(super) fn id_parts(id: &str) -> Option<(i64, &str, u32)> {
    let (rest, tail) = id.rsplit_once('-')?;
    let (rest, pid) = rest.rsplit_once('-')?;
    let (millis, from) = rest.split_once('-')?;
    let alphanumeric = !tail.is_empty() && tail.bytes().all(|byte| byte.is_ascii_alphanumeric());
    if !alphanumeric || from.is_empty() {
        return None;
    }
    Some((millis.parse().ok()?, from, pid.parse().ok()?))
}

/// `message`, as a worker's session `holding` sent it at `now` (in
/// milliseconds), written again by the node with only the fields the mesh
/// reads, each judged: its id of the mesh's shape, naming its sender and
/// stamped within a minute of the node's clock at its time to the
/// millisecond; its sender one of the session's names; every group it
/// goes to within the worker's reach; and no intent but news, a question
/// or a finding. Anything else in it is let go. Its process is `pid`, the
/// connection's as this machine's kernel names it, not the one its id
/// gives: a fenced session runs in a process namespace of its own, where
/// every one is 1, and the harness hands a peer only what a process
/// other than its own wrote, so lanes on rooms dropped each other's words
/// as their own (2 December, room to room).
pub(super) fn rebuilt(
    message: &Value,
    holding: &Holding,
    pid: i32,
    now: i64,
) -> Result<(String, Value), String> {
    let words = |field: &str| -> Result<Option<&str>, String> {
        match message.get(field) {
            None | Some(Value::Null) => Ok(None),
            Some(Value::String(said)) => Ok(Some(said)),
            Some(_) => Err(format!("its {field} isn't words")),
        }
    };
    let id = words("id")?.ok_or("a message has an id")?;
    let (millis, named, _) =
        id_parts(id).ok_or_else(|| format!("{id} isn't of the mesh's shape"))?;
    if (now - millis).abs() > SENT_WITHIN {
        return Err(format!(
            "{id} was stamped more than a minute from the node's clock"
        ));
    }
    let at = words("at")?.ok_or("a message says when it was sent")?;
    let stamped = at
        .parse::<jiff::Timestamp>()
        .map_err(|error| format!("its time {at:?}: {error}"))?;
    if stamped.as_millisecond() != millis {
        return Err(format!("its time {at} isn't its id's"));
    }
    let from = words("from")?.ok_or("a message names its sender")?;
    if from != named {
        return Err(format!("{id} names {named} as its sender, not {from}"));
    }
    if !holding
        .names
        .iter()
        .any(|name| name.eq_ignore_ascii_case(from))
    {
        return Err(format!(
            "{from} isn't a name of {}, present here",
            holding.session
        ));
    }
    let to = targets(message.get("to"), holding)?;
    let text = words("text")?.ok_or("a message says something")?;
    let mut body = json!({
        "v": 1, "id": id, "at": at, "from": from, "to": to, "text": text, "pid": pid,
    });
    match words("intent")? {
        None => {}
        Some(intent @ ("fyi" | "question" | "finding")) => body["intent"] = json!(intent),
        Some(intent) => return Err(format!("a worker can't say a {intent}")),
    }
    if message.get("endsHold").and_then(Value::as_bool) == Some(true) {
        return Err("a worker can't end a hold".to_owned());
    }
    for field in ["re", "supersedes"] {
        if let Some(said) = words(field)? {
            body[field] = json!(said);
        }
    }
    if message.get("hosted").and_then(Value::as_bool) == Some(true) {
        body["hosted"] = json!(true);
    }
    if let Some(invite) = words("invite")? {
        if !own_quest(invite, holding) {
            return Err(format!(
                "a worker invites only to its own quest, not {invite}"
            ));
        }
        body["invite"] = json!(invite);
    }
    Ok((id.to_owned(), body))
}

/// The groups `to` names, as the mesh writes them, when each is within
/// `holding`'s reach: a peer by address, or its own quest.
fn targets(to: Option<&Value>, holding: &Holding) -> Result<Vec<String>, String> {
    let to = to
        .and_then(Value::as_array)
        .filter(|to| !to.is_empty())
        .ok_or("a message goes to a list of groups")?;
    to.iter()
        .map(|target| {
            let target = target.as_str().ok_or("each group it goes to is words")?;
            let peer = target.strip_prefix('@').is_some_and(|address| {
                !address.is_empty() && address.bytes().all(|byte| byte.is_ascii_alphanumeric())
            });
            if peer || own_quest(target, holding) {
                Ok(target.to_owned())
            } else {
                Err(format!(
                    "{target} is beyond a worker's reach: its own quest and peers by address"
                ))
            }
        })
        .collect()
}

/// Whether `target` is `holding`'s own quest's group.
fn own_quest(target: &str, holding: &Holding) -> bool {
    holding.quest.is_some() && mesh::group_for(target) == holding.quest
}
