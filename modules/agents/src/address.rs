//! An address's shape, and what's done with a name out of it. A session
//! writes its own presence, and the shell reads one itself, so every
//! name the daemon takes for an address is a session's own word: what
//! its presence lists, who it says orchestrates it, and what an ask
//! names its session by. Each is held to the one rule here before it's
//! matched, shown or sent.

use std::collections::HashSet;
use std::sync::{Mutex, OnceLock};

use serde_json::Value;

/// The most letters an address has: a harness mints six or eight, and a
/// case's stand-ins are shorter.
const ADDRESS_MOST: usize = 12;

/// Whether `address` has an address's shape: ASCII letters and digits,
/// twelve at most (`ADDRESS_MOST`). What a session goes by goes out as
/// written: to the shell as where a talk went, which its sent row and a
/// start's seed say, and to the node as where a steer goes. So one with
/// a line break in it, or whose capitals read as another's (the long s
/// turns to S), is no address at all (Y2YBTS, 2026-12-10).
pub fn shaped(address: &str) -> bool {
    (1..=ADDRESS_MOST).contains(&address.len())
        && address.bytes().all(|byte| byte.is_ascii_alphanumeric())
}

/// An address in the capitals it's matched by: ASCII's, so no letter
/// outside an address's shape turns into one inside it.
pub fn capitals(address: &str) -> String {
    address.to_ascii_uppercase()
}

/// The most names refused for their shape that are said, so a presence
/// rewriting its own can't fill the journal.
const REFUSED_MOST: usize = 64;

/// Whether `name` is said now as refused for its shape, given those
/// `said` before: each once, the first `REFUSED_MOST` of them, and with
/// it whether it's the last that will be.
fn said_in(said: &mut HashSet<String>, name: &str) -> Option<bool> {
    if said.len() >= REFUSED_MOST || said.contains(name) {
        return None;
    }
    said.insert(name.to_owned());
    Some(said.len() == REFUSED_MOST)
}

/// Says once in the journal that a presence's `field` names `spelt`,
/// which is no address: as JSON spells it, so what no line shows is
/// spelt out, and cut short. Every reader after reads the session as
/// going by none and says only that. The last one said says it is,
/// since any refused past it leaves no line until the daemon starts
/// again.
fn refused(field: &str, spelt: &str) {
    static SAID: OnceLock<Mutex<HashSet<String>>> = OnceLock::new();
    let shown: String = spelt.chars().take(2 * ADDRESS_MOST).collect();
    let said = SAID
        .get_or_init(Mutex::default)
        .lock()
        .ok()
        .and_then(|mut said| said_in(&mut said, &shown));
    let Some(last) = said else {
        return;
    };
    eprintln!(
        "agents: a presence's {field} names {shown}, which has no address's shape, so it's \
         read as naming none"
    );
    if last {
        eprintln!(
            "agents: that's the last such name said: {REFUSED_MOST} are, and any more go \
             unsaid until this daemon starts again"
        );
    }
}

/// `name` where it has an address's shape. One that hasn't is said
/// (`refused`) as what its presence's `field` names, but for an empty
/// one, which is how a field says none.
pub fn kept<'a>(field: &str, name: &'a str) -> Option<&'a str> {
    if shaped(name) {
        return Some(name);
    }
    if !name.is_empty() {
        refused(field, &Value::from(name).to_string());
    }
    None
}

/// An entry of a presence's `addresses` where it's an address. One
/// that's no string, or an empty one, is refused and said as any other
/// is: a list names what it holds, and a first that names nothing
/// leaves its session with no address.
pub fn listed(entry: &Value) -> Option<&str> {
    match entry.as_str() {
        Some(name) if !name.is_empty() => kept("addresses", name),
        _ => {
            refused("addresses", &entry.to_string());
            None
        }
    }
}

/// The address an `ask` names its session by, in the capitals it's
/// matched by, or why it names none: in words of its own for a name
/// given out of an address's shape, so that refusal isn't read as a
/// field left out.
pub fn asked_by(ask: &str, name: Option<&str>) -> Result<String, String> {
    match name {
        Some(name) if shaped(name) => Ok(capitals(name)),
        Some(name) if !name.is_empty() => {
            let shown: String = name.chars().take(2 * ADDRESS_MOST).collect();
            Err(format!(
                "{ask} names {shown:?}, which has no address's shape, so it's for no session"
            ))
        }
        _ => Err(format!("{ask} names the session it's for by its address")),
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn an_address_is_letters_and_digits_twelve_at_most() {
        for fits in ["P", "skiff7", "ABCDEFGHIJKL"] {
            assert!(shaped(fits), "{fits:?} is one");
        }
        for odd in ["", "AB\nCD", "\u{17f}KIFF", "A-B", "A B", "ABCDEFGHIJKLM"] {
            assert!(!shaped(odd), "{odd:?} is none");
            assert_eq!(kept("addresses", odd), None, "so {odd:?} isn't kept");
        }
        assert_eq!(
            (
                listed(&json!("skiff7")),
                listed(&json!(7)),
                listed(&json!(""))
            ),
            (Some("skiff7"), None, None),
            "a list's entry is one only where it's a string of the shape"
        );
        assert_eq!(
            capitals("\u{17f}kiff7"),
            "\u{17f}KIFF7",
            "its capitals are ASCII's, so the long s stays no S"
        );
    }

    #[test]
    fn a_name_refused_for_its_shape_is_said_once_and_only_the_first_of_them() {
        let mut said = HashSet::new();
        assert_eq!(
            (said_in(&mut said, "odd"), said_in(&mut said, "odd")),
            (Some(false), None),
            "each is said once"
        );
        let rest: Vec<_> = (1..=REFUSED_MOST)
            .map(|at| said_in(&mut said, &format!("odd {at}")))
            .collect();
        assert_eq!(
            rest[REFUSED_MOST - 3..],
            [Some(false), Some(true), None],
            "the last one said says it is, and none past it is said"
        );
    }

    #[test]
    fn an_ask_names_its_session_by_an_address_of_the_shape_or_says_which_it_lacks() {
        assert_eq!(
            asked_by("pause", Some("skiff7")),
            Ok("SKIFF7".to_owned()),
            "one of the shape is taken in its capitals"
        );
        assert_eq!(
            asked_by("pause", Some("SKIFF-1")),
            Err(
                "pause names \"SKIFF-1\", which has no address's shape, so it's for no session"
                    .to_owned()
            ),
            "a name given out of the shape is refused naming it"
        );
        assert_eq!(
            (asked_by("pause", Some("")), asked_by("pause", None)),
            (
                Err("pause names the session it's for by its address".to_owned()),
                Err("pause names the session it's for by its address".to_owned())
            ),
            "and one left out is refused as left out"
        );
    }
}
