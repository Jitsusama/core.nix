//! A worker's message, written again by the node before it is kept:
//! only the fields the mesh reads, each judged, so a session says
//! nothing beyond its reach and nothing as another.

use serde_json::{Value, json};

use super::SENT_WITHIN;
use super::holding::{GROUP_SHOWN, Holding, LONGEST_GROUP, group_said};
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
/// millisecond; its sender one of the session's names; each it goes to a
/// peer by address or a group, never the machine's; no intent but
/// news, a question or a finding; and what it withdraws one of its own.
/// Anything else in it is let go. Its process is `pid`, the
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
    let to = targets(message.get("to"))?;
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
    if let Some(answered) = words("re")? {
        body["re"] = json!(answered);
    }
    if let Some(withdrawn) = words("supersedes")? {
        // A session hears every group it lists, so it knows the ids of
        // others' questions there, and what waits on an answer takes a
        // message for withdrawn on this field alone.
        let own = id_parts(withdrawn).is_some_and(|(_, sender, _)| {
            (holding.names.iter()).any(|name| name.eq_ignore_ascii_case(sender))
        });
        if !own {
            let shown: String = withdrawn.chars().take(GROUP_SHOWN).collect();
            return Err(format!(
                "a worker withdraws only what it said, and {shown:?} isn't from a name of {}",
                holding.session
            ));
        }
        body["supersedes"] = json!(withdrawn);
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

/// The groups `to` names, each as the mesh writes it, when each is one
/// a worker may say to: a peer by address, or a group of the mesh's
/// that is neither the machine's, which steers every session here, nor
/// one beyond a worker ([`mesh::beyond_a_worker`]): a whole kind named
/// alone or the receptors' network. A lane works with cells of other
/// quests, so it says to their groups as any session does (ruled on
/// 4 December 2026); what it may say there is still no hold, pivot or
/// end of one. A group is written as the mesh writes it, lower case
/// with `/` between its parts, however the session spelled it, so the
/// file, the link and a watch agree on which it is, and is no longer
/// than [`LONGEST_GROUP`], as one a presence lists is.
fn targets(to: Option<&Value>) -> Result<Vec<String>, String> {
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
            if peer {
                Ok(target.to_owned())
            } else if target.starts_with('#') && target.len() > LONGEST_GROUP {
                let shown: String = target.chars().take(GROUP_SHOWN).collect();
                Err(format!(
                    "the group starting {shown:?} is {} bytes long, and a worker says to \
                     one of at most {LONGEST_GROUP}",
                    target.len()
                ))
            } else if let Some(group) = group_said(target) {
                match mesh::beyond_a_worker(&group) {
                    Some(why) => Err(format!("{target} is {why}")),
                    None => Ok(group),
                }
            } else if mesh::machine_wide(target) {
                Err(format!(
                    "{target} is the whole machine's, which a worker hears and can't say \
                     to: answer what is said there with a message of its own, by address"
                ))
            } else {
                Err(format!(
                    "{target} is no group of the mesh's, nor a peer by address"
                ))
            }
        })
        .collect()
}

/// Whether `target` is `holding`'s own quest's group.
fn own_quest(target: &str, holding: &Holding) -> bool {
    holding.quest.is_some() && mesh::group_for(target) == holding.quest
}
