//! What a message that crossed a realm by a flow is written as, in
//! the mesh's own file of it.

use serde_json::{Value, json};

use super::target_for;
use crate::record::Message;

/// The mesh file of a message that crossed from `from_realm` by a flow,
/// written by process `pid`: its text alone, under the id it was sent
/// with, marked with the realm it came from.
pub fn crossed(message: &Message, from_realm: &str, pid: u32) -> Value {
    let mut body = json!({
        "v": 1,
        "id": message.id,
        "at": message.at,
        "from": message.from,
        "to": message.groups.iter().map(target_for).collect::<Vec<_>>(),
        "text": message.text,
        "pid": pid,
        "fromRealm": from_realm,
    });
    if let Some(intent) = message.intent {
        body["intent"] = json!(intent);
    }
    if let Some(re) = &message.re {
        body["re"] = json!(re);
    }
    body
}
