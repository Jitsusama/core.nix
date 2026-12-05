//! A worker's message, written again by the node before it is kept:
//! only the fields the mesh reads, each judged, so a session says
//! nothing beyond its reach and nothing as another, and beside them
//! the one object its harness carries for itself, bounded and unread.

use serde_json::{Value, json};

use super::SENT_WITHIN;
use super::holding::{GROUP_SHOWN, Holding};
use crate::listed::{LONGEST_GROUP, MOST_GROUPS, group_said};
use crate::mesh;

/// How many bytes a message's `omni` may take, as the node writes it:
/// four times the largest record its harness says today, a question to
/// the person whole at one to two kilobytes, so what a harness adds to
/// a message is a few kilobytes on every link and in every watch that
/// carries it.
const OMNI_AT_MOST: usize = 8 * 1024;

/// How many objects and lists deep a message's `omni` may nest, itself
/// counted: twice what a question's record nests today. A line is read
/// only so deep, 128 as the node reads one, and a message is said in
/// lines that wrap it deeper than the one a worker sends it in, as a
/// list of messages does. So without this a session could say one its
/// node kept and no such line could then be read with.
const OMNI_DEEPEST: usize = 8;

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
/// Its `omni` is kept beside them where it is an object the node writes
/// in [`OMNI_AT_MOST`] bytes or fewer, nesting no deeper than
/// [`OMNI_DEEPEST`] ([`omni`]). Anything else in it
/// is let go. Its process is `pid`, the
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
        // Held to the name this message is from, not to any name the
        // presence lists, which a session writes as it likes
        // ([`mesh::withdraws_anothers`]).
        body["supersedes"] = json!(withdrawn);
        if mesh::withdraws_anothers(&body) {
            let shown: String = withdrawn.chars().take(GROUP_SHOWN).collect();
            return Err(format!(
                "a worker withdraws only what it said under the same name, and {shown:?} \
                 isn't from {from}"
            ));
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
    if let Some(omni) = omni(message.get("omni"))? {
        body["omni"] = omni.clone();
    }
    Ok((id.to_owned(), body))
}

/// What a message says as its `omni`, where it says one a worker may:
/// an object the node writes in [`OMNI_AT_MOST`] bytes or fewer, that
/// nests no deeper than [`OMNI_DEEPEST`]. It is the harness's own, as
/// a question to the person carries its record and each later state
/// of it, and the node reads nothing in it: a name there that the mesh
/// reads at a message's top, as `intent`, `re` or `endsHold`, steers,
/// answers and ends nothing, and who said it is the message's sender,
/// whatever it names. So its reader is the harness alone, which takes
/// it as its sender's word. Anything but an object, and one past
/// either bound, refuses the message rather than send it short of
/// what its text counts on, saying the bound and nothing it held,
/// which is a session's to write.
fn omni(said: Option<&Value>) -> Result<Option<&Value>, String> {
    match said {
        None | Some(Value::Null) => Ok(None),
        Some(object @ Value::Object(_)) => {
            let deep = depth(object);
            if deep > OMNI_DEEPEST {
                return Err(format!(
                    "its omni nests {deep} deep, and a worker says one at most \
                     {OMNI_DEEPEST} deep"
                ));
            }
            let bytes = object.to_string().len();
            if bytes > OMNI_AT_MOST {
                return Err(format!(
                    "its omni is {bytes} bytes as the node writes it, and a worker says \
                     one of at most {OMNI_AT_MOST}"
                ));
            }
            Ok(Some(object))
        }
        Some(_) => Err("its omni isn't an object".to_owned()),
    }
}

/// How many objects and lists deep `value` nests, itself counted where
/// it is one. It was read from a line, so it nests no deeper than a
/// line is read.
fn depth(value: &Value) -> usize {
    match value {
        Value::Object(within) => 1 + within.values().map(depth).max().unwrap_or(0),
        Value::Array(within) => 1 + within.iter().map(depth).max().unwrap_or(0),
        _ => 0,
    }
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
/// than [`LONGEST_GROUP`], as one a presence lists is, and so is a
/// peer's address. A message goes to at most [`MOST_GROUPS`], as a
/// presence lists at most, each once: every one is judged against
/// every member by each link and watch that carries it.
fn targets(to: Option<&Value>) -> Result<Vec<String>, String> {
    let to = to
        .and_then(Value::as_array)
        .filter(|to| !to.is_empty())
        .ok_or("a message goes to a list of groups")?;
    if to.len() > MOST_GROUPS {
        return Err(format!(
            "a worker says to at most {MOST_GROUPS} groups and peers at once, not {}",
            to.len()
        ));
    }
    let mut written: Vec<String> = Vec::with_capacity(to.len());
    for target in to {
        let target = one_target(target)?;
        if !written.contains(&target) {
            written.push(target);
        }
    }
    Ok(written)
}

/// `target`, one a worker's message goes to, as the mesh writes it,
/// when a worker may say to it ([`targets`]).
fn one_target(target: &Value) -> Result<String, String> {
    let target = target.as_str().ok_or("each group it goes to is words")?;
    let peer = target.strip_prefix('@').is_some_and(|address| {
        !address.is_empty() && address.bytes().all(|byte| byte.is_ascii_alphanumeric())
    });
    if (peer || target.starts_with('#')) && target.len() > LONGEST_GROUP {
        let shown: String = target.chars().take(GROUP_SHOWN).collect();
        let what = if peer { "peer" } else { "group" };
        return Err(format!(
            "the {what} starting {shown:?} is {} bytes long, and a worker says to one of \
             at most {LONGEST_GROUP}",
            target.len()
        ));
    }
    if peer {
        return Ok(target.to_owned());
    }
    if let Some(group) = group_said(target) {
        return match mesh::beyond_a_worker(&group) {
            Some(why) => Err(format!("{target} is {why}")),
            None => Ok(group),
        };
    }
    if mesh::machine_wide(target) {
        return Err(format!(
            "{target} is the whole machine's, which a worker hears and can't say to: \
             answer what is said there with a message of its own, by address"
        ));
    }
    Err(format!(
        "{target} is no group of the mesh's, nor a peer by address"
    ))
}

/// Whether `target` is `holding`'s own quest's group.
fn own_quest(target: &str, holding: &Holding) -> bool {
    holding.quest.is_some() && mesh::group_for(target) == holding.quest
}
