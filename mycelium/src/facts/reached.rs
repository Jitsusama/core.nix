//! The networks a machine reaches, as its record says them and as
//! another machine's node reads them.

use std::collections::BTreeMap;

use serde::Serialize;
use serde_json::Value;

/// What the log calls it.
const WHAT: &str = "what a machine reaches";

/// What a machine reaches as its record says it: whether each
/// network answered, by its name, left out by the record where it
/// names none.
pub(super) fn serialize<S: serde::Serializer>(
    reached: &impl Serialize,
    to: S,
) -> Result<S::Ok, S::Error> {
    reached.serialize(to)
}

/// What another node said a machine reaches: each network it names
/// with a yes or a no. What it says under a name with any other
/// word is left out, and so is what it says under the name
/// `serde_json` keeps to itself ([`crate::heard::written`]): a
/// record says what it reaches again, and a reader that takes what
/// it hears with `serde_json`'s own reader of a value fails on a map
/// that opens with that name. A word that is no map of names is none
/// said. So a newer node's word costs its record only what this
/// build can't read of it, never the whole machine, and the log is
/// told ([`super::known_here::unknown`]).
pub(super) fn deserialize<'de, D: serde::Deserializer<'de>>(
    said: D,
) -> Result<BTreeMap<String, bool>, D::Error> {
    let said = crate::heard::word(said)?;
    let Some(named) = said.as_object() else {
        super::known_here::unknown(WHAT, &said, "reads as none said");
        return Ok(BTreeMap::new());
    };
    let read = |(name, answered): (&String, &Value)| Some((name.clone(), answered.as_bool()?));
    let networks = named
        .iter()
        .filter(|(name, _)| !crate::heard::written(name));
    let reached: BTreeMap<_, _> = networks.filter_map(read).collect();
    if reached.len() < named.len() {
        let more = "a map of more than networks with a yes or a no";
        super::said_unknown(WHAT, more, "leaves the rest out");
    }
    Ok(reached)
}
