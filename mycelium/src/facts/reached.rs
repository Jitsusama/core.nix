//! The networks a machine reaches, as its record says them and as
//! another machine's node reads them.

use std::collections::BTreeMap;

use serde::Serialize;
use serde_json::Value;

/// What the log calls it.
const WHAT: &str = "what a machine reaches";

/// How many networks are kept of what another node said a machine
/// reaches, the first by name: a record says them again, so past
/// them it would grow with whatever a machine's node said.
const MOST: usize = 64;

/// How long a network's name may be, in bytes, to be kept.
const LONGEST: usize = 64;

/// What the log is told was said where any of it is left out.
const MORE: &str = "more than 64 networks, each named in 64 bytes at most with a yes or a no";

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
/// with a yes or a no, [`MOST`] of them, each named in [`LONGEST`]
/// bytes. What it says under a name with any other word is left
/// out, and so is what it says under the name `serde_json` keeps to
/// itself ([`crate::heard::written`]): a record says what it
/// reaches again, and a reader that takes what it hears with
/// `serde_json`'s own reader of a value fails on a map that opens
/// with that name. A network left out is unknown, never one that
/// didn't answer. A word that is no map of names, or holds a word
/// past reading, is none said. So a newer node's word costs its
/// record only what this build can't read of it, never the whole
/// machine, and the log is told, of what is no map by its shape
/// alone ([`super::known_here::misshapen`]).
pub(super) fn deserialize<'de, D: serde::Deserializer<'de>>(
    said: D,
) -> Result<BTreeMap<String, bool>, D::Error> {
    let said = crate::heard::word(said)?;
    let Some(named) = said.as_object() else {
        super::known_here::misshapen(WHAT, &said, "reads as none said");
        return Ok(BTreeMap::new());
    };
    let network = |name: &str| name.len() <= LONGEST && !crate::heard::written(name);
    let read = |(name, answered): (&String, &Value)| Some((name.clone(), answered.as_bool()?));
    let networks = named.iter().filter(|(name, _)| network(name));
    let reached: BTreeMap<_, _> = networks.filter_map(read).take(MOST).collect();
    if reached.len() < named.len() {
        super::said_unknown(WHAT, MORE, "reads without the rest");
    }
    Ok(reached)
}
