//! How much a machine's cells talked, as another node's word of it is
//! read into a record.

use std::collections::BTreeMap;

/// The most cells a machine's facts say the talk of
/// ([`super::Machine::talked`]): past them a record would grow with
/// whatever another machine's node said.
pub const MOST_TALKED: usize = 256;

/// How much a machine's cells talked, as its node said it
/// ([`super::Machine::talked`]): each count that is a number of none
/// or more, under a name a cell's address could be in capitals, the
/// first [`MOST_TALKED`] by name. Anything else costs its record only
/// this, never the whole machine, and the key is noted where a word
/// that says some talk reads as none.
pub(super) fn heard<'de, D: serde::Deserializer<'de>>(
    said: D,
) -> Result<Option<BTreeMap<String, f64>>, D::Error> {
    let said = match crate::heard::misread::word("talked", said)? {
        serde_json::Value::Object(said) => said,
        other => {
            crate::heard::misread::lost("talked", &other);
            return Ok(None);
        }
    };
    let said_some = !said.is_empty();
    let named = |name: &str| {
        crate::forage::is_address(name) && !name.bytes().any(|byte| byte.is_ascii_lowercase())
    };
    let mut talked: BTreeMap<String, f64> = said
        .into_iter()
        .filter(|(name, _)| named(name))
        .filter_map(|(name, count)| Some((name, count.as_f64()?)))
        // Minus nothing is no less than nothing, and no count either.
        .filter(|(_, count)| count.is_finite() && count.is_sign_positive())
        .collect();
    // By name, whatever order the word came in.
    while talked.len() > MOST_TALKED {
        talked.pop_last();
    }
    if said_some && talked.is_empty() {
        crate::heard::misread::note("talked");
    }
    Ok(Some(talked).filter(|talked| !talked.is_empty()))
}
