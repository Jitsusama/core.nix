//! The networks a machine reaches, as its record says them and as
//! another machine's node reads them.

use std::collections::BTreeMap;

use serde::Serialize;

/// What the log calls it.
const WHAT: &str = "what a machine reaches";

/// How many networks are kept of what another node said a machine
/// reaches, the first by name: a record says them again, so past
/// them it would grow with whatever a machine's node said.
const MOST: usize = 64;

/// How long a network's name may be, in bytes, to be kept.
const LONGEST: usize = 64;

/// What the log is told was said where a network is left out for
/// its name's length.
const LONG: &str = "a network named in more than 64 bytes";

/// And where it is left out for the name it is under.
const WRITTEN: &str = "a network under the name one library keeps for a word's own text";

/// And where it says neither that it answered nor that it didn't.
const UNANSWERED: &str = "a network with no yes or no";

/// And where it is one more than are kept.
const MORE: &str = "more than 64 networks";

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
/// machine, and the log is told: of what is no map by its shape
/// alone ([`super::known_here::misshapen`]), and of what is left out
/// by which of these it was, once each.
pub(super) fn deserialize<'de, D: serde::Deserializer<'de>>(
    said: D,
) -> Result<BTreeMap<String, bool>, D::Error> {
    let said = crate::heard::misread::word("reached", said)?;
    let Some(named) = said.as_object() else {
        crate::heard::misread::lost("reached", &said);
        super::known_here::misshapen(WHAT, &said, "reads as none said");
        return Ok(BTreeMap::new());
    };
    let mut reached = BTreeMap::new();
    let mut left = Vec::new();
    for (name, answered) in named {
        let why = match answered.as_bool() {
            _ if crate::heard::written(name) => WRITTEN,
            _ if name.len() > LONGEST => LONG,
            None => UNANSWERED,
            Some(_) if reached.len() >= MOST => MORE,
            Some(answered) => {
                reached.insert(name.clone(), answered);
                continue;
            }
        };
        if !left.contains(&why) {
            left.push(why);
        }
    }
    for why in left {
        let reads = if why == MORE {
            "reads the first 64 by name"
        } else {
            "reads without it"
        };
        crate::heard::misread::note("reached");
        super::known_here::said_shape(WHAT, why, reads);
    }
    Ok(reached)
}
