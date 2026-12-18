//! What is read of a session's record here, which is all that is asked
//! of the node and all that is kept of what it answers.
//!
//! A node says a session again whenever its presence is written, and a
//! presence says far more than the to-dos: what its session spends,
//! which step it is at, whether it is in a turn. A realm of hundreds of
//! sessions so moves something every second, and the to-dos were read
//! again of every session at each, though a to-do reads otherwise only
//! by the few fields named here ([`FIELDS`]). So the node is asked for
//! those alone ([`asked`]), and each answer is cut to them before it is
//! taken ([`of`]), whatever the node sent: then a session moves, for
//! this daemon, only where something read of it does, and the to-dos
//! are read again only then. A field read of a session that is not
//! named here reads as nothing, in every case and on every machine, so
//! one can't come to be read without being named.
//!
//! How a session stands is read by three words alone: that the node
//! says it `ended` or `unreachable`, and that its presence says it
//! `parked` ([`COUNTED`]). Any other word for it, as `busy` and `idle`
//! turn about at every turn, is kept as none.

use serde_json::{Map, Value, json};

/// Each field read of a session's record, as a path of keys joined by
/// dots, the way a node's watch is asked for fields. `key` is every
/// record's, asked or not.
const FIELDS: [&str; 12] = [
    "address",
    "here",
    "machine",
    "state",
    "presence.began",
    "presence.ended",
    "presence.quest",
    "presence.questInfo.id",
    "presence.session",
    "presence.state",
    "presence.toDos",
    "presence.toDosHeld",
];

/// The field that says a session spoke: when the node last heard it,
/// which moves at each writing of its presence. Asked for so a change
/// still names each session said again, which is what sends his done
/// sooner and counts a saying (`Said::spoke`, kept.rs), and never kept.
const SPOKE: &str = "heard";

/// The only words read of the two fields that say how a session
/// stands: any other is kept as no word at all.
const COUNTED: [(&str, &[&str]); 2] = [
    ("state", &["ended", "unreachable"]),
    ("presence.state", &["parked"]),
];

/// What the node's watch of its sessions is asked: only the fields
/// read here, and when each was heard. A node from before a watch
/// named fields sends each record whole, which [`of`] cuts the same.
pub fn asked() -> Value {
    let fields: Vec<&str> = FIELDS.iter().copied().chain([SPOKE]).collect();
    json!({"kind": "session", "fields": fields})
}

/// An answer of the sessions' watch, each record and change in it cut
/// to what is read here. A change still names its session, so one that
/// moved nothing read is taken as moving nothing, and a field of the
/// record's own that a change takes away, or says in a word that isn't
/// counted, is taken away.
pub fn of(answer: &Value) -> Value {
    let each = |name: &str, changes: bool| {
        let said = answer.get(name)?.as_array()?;
        let cut = said.iter().map(|one| match one.as_object() {
            Some(record) => Value::Object(cut(record, "", changes)),
            None => one.clone(),
        });
        Some((name.to_owned(), Value::Array(cut.collect())))
    };
    let gone = answer
        .get("gone")
        .map(|gone| ("gone".to_owned(), gone.clone()));
    let said = [each("records", false), each("changed", true), gone];
    Value::Object(said.into_iter().flatten().collect())
}

/// The fields of `said`, an object at `under` in a record, that are
/// read here. Where it is a change's own fields (`changes`), one taken
/// away stays so, and so does one whose word isn't counted: a change
/// is laid over the record held, field by field. Deeper, an object is
/// said whole, and what isn't read of it is left out, the object too
/// where nothing of it is read.
fn cut(said: &Map<String, Value>, under: &str, changes: bool) -> Map<String, Value> {
    let mut kept = Map::new();
    for (name, value) in said {
        let path = format!("{under}{name}");
        let within = format!("{path}.");
        let read = FIELDS.contains(&path.as_str());
        let holds = FIELDS.iter().any(|field| field.starts_with(&within));
        let value = match value {
            _ if under.is_empty() && name == "key" => Some(value.clone()),
            Value::Object(deeper) if holds => {
                let deeper = cut(deeper, &within, false);
                (under.is_empty() || !deeper.is_empty()).then_some(Value::Object(deeper))
            }
            Value::Null => None,
            _ if read && counted(&path, value) => Some(value.clone()),
            _ => None,
        };
        match value {
            Some(value) => {
                kept.insert(name.clone(), value);
            }
            None if changes && (read || holds) => {
                kept.insert(name.clone(), Value::Null);
            }
            None => {}
        }
    }
    kept
}

/// Whether the word `value` says at `path` is one read here: any, but
/// for a field that says how a session stands, read by a few alone.
fn counted(path: &str, value: &Value) -> bool {
    let words = COUNTED.iter().find(|(field, _)| *field == path);
    words.is_none_or(|(_, words)| value.as_str().is_some_and(|word| words.contains(&word)))
}
