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

/// The most of a name a line shows: twice an address's most.
const SHOWN_MOST: usize = 2 * ADDRESS_MOST;

/// A name as a line shows it: its first `SHOWN_MOST` characters, cut
/// before they're spelt so the line always holds a whole quoted string
/// and a long name costs no more than a short one, each outside
/// printable ASCII spelt out (the long s as `\u{17f}`, a line break as
/// `\n`, a letter no face draws by its number), and said to go on
/// where it was cut.
fn spelt(name: &str) -> String {
    let cut: String = name.chars().take(SHOWN_MOST).collect();
    let on = if name.chars().nth(SHOWN_MOST).is_some() {
        " and on"
    } else {
        ""
    };
    format!("\"{}\"{on}", cut.escape_default())
}

/// What stands where a name goes, as a line shows it: a string spelt
/// (`spelt`), and anything else by its kind alone, so `7` isn't shown
/// as though it were a name of the shape and a list isn't written out.
fn shown(entry: &Value) -> String {
    match entry {
        Value::String(name) => spelt(name),
        Value::Null => "a null".to_owned(),
        Value::Bool(_) => "a true or false".to_owned(),
        Value::Number(_) => "a number".to_owned(),
        Value::Array(_) => "a list".to_owned(),
        Value::Object(_) => "a record".to_owned(),
    }
}

/// The lines the journal is given for `session`'s presence naming
/// `named` (as `shown` or `spelt` show it) in its `field`, which is no
/// address, given those `said` before: one, once for each session,
/// field and name, so the line says whose presence to look at and a
/// second session naming the same isn't left unsaid; and after the
/// last that will be said, a line saying so, since any refused past it
/// leaves none until the daemon starts again.
fn lines(said: &mut HashSet<String>, session: &str, field: &str, named: &str) -> Vec<String> {
    let whose = spelt(session);
    let Some(last) = said_in(said, &format!("{whose} {field} {named}")) else {
        return Vec::new();
    };
    let line = format!(
        "agents: session {whose}'s presence names {named} in its {field}, which has no \
         address's shape, so it's read as naming none"
    );
    let ends = format!(
        "agents: that's the last such name said: {REFUSED_MOST} are, and any more go unsaid \
         until this daemon starts again"
    );
    if last { vec![line, ends] } else { vec![line] }
}

/// Says in the journal what `lines` gives. Every reader after reads the
/// session as going by none and says only that.
fn refused(session: &str, field: &str, named: &str) {
    static SAID: OnceLock<Mutex<HashSet<String>>> = OnceLock::new();
    let Ok(mut said) = SAID.get_or_init(Mutex::default).lock() else {
        return;
    };
    for line in lines(&mut said, session, field, named) {
        eprintln!("{line}");
    }
}

/// What was `read` of `session`'s presence in its `field`, or none
/// where what stands there is refused, which is then said (`refused`)
/// as the read shows it.
fn or_said<T>(session: &str, field: &str, read: Result<T, String>) -> Option<T> {
    match read {
        Ok(read) => Some(read),
        Err(named) => {
            refused(session, field, &named);
            None
        }
    }
}

/// `name` where it has an address's shape, else how a line shows it.
fn name_of(name: &str) -> Result<&str, String> {
    if shaped(name) {
        Ok(name)
    } else {
        Err(spelt(name))
    }
}

/// `name` where it has an address's shape. One that hasn't is said as
/// what `session`'s presence names in its `field`, but for an empty
/// one, which is how a field says none.
pub fn kept<'a>(session: &str, field: &str, name: &'a str) -> Option<&'a str> {
    if name.is_empty() {
        return None;
    }
    or_said(session, field, name_of(name))
}

/// The entries of a presence's `addresses`: its list's, and none where
/// it's left out, else how a line shows what stands where a list goes.
fn list_of(addresses: Option<&Value>) -> Result<&[Value], String> {
    match addresses {
        Some(Value::Array(named)) => Ok(named),
        None | Some(Value::Null) => Ok(&[]),
        Some(other) => Err(format!("{} where a list goes", shown(other))),
    }
}

/// The entries of the `addresses` that `session`'s presence names. One
/// that's no list holds none, and is said as a refused entry is: a
/// session going by no address is otherwise told apart from one never
/// named only by reading its presence.
pub fn entries<'a>(session: &str, addresses: Option<&'a Value>) -> &'a [Value] {
    or_said(session, "addresses", list_of(addresses)).unwrap_or_default()
}

/// An entry of a presence's `addresses` where it's an address, else
/// how a line shows it: one that's no string, or an empty one, too.
fn entry_of(entry: &Value) -> Result<&str, String> {
    match entry.as_str() {
        Some(name) if shaped(name) => Ok(name),
        _ => Err(shown(entry)),
    }
}

/// An entry of the `addresses` of `session`'s presence where it's an
/// address. Any other is refused and said: a list names what it holds,
/// and a first that names nothing leaves its session with no address.
pub fn listed<'a>(session: &str, entry: &'a Value) -> Option<&'a str> {
    or_said(session, "addresses", entry_of(entry))
}

/// The address an `ask` names its session by (`name`, the ask's own
/// field), in the capitals it's matched by, or why it names none: in
/// words of its own for one given out of an address's shape, a name or
/// no string at all, so that refusal isn't read as a field left out.
/// Its words reach Joel's foot, so the name is shown as `spelt` shows
/// one: a long s there would pass for an f.
pub fn asked_by(ask: &str, name: &Value) -> Result<String, String> {
    match name {
        Value::String(name) if shaped(name) => Ok(capitals(name)),
        Value::Null => Err(format!("{ask} names the session it's for by its address")),
        Value::String(name) if name.is_empty() => {
            Err(format!("{ask} names the session it's for by its address"))
        }
        odd => Err(format!(
            "{ask} names {}, which has no address's shape, so it's for no session",
            shown(odd)
        )),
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
            assert_eq!(kept("s-1", "addresses", odd), None, "so {odd:?} isn't kept");
        }
        assert_eq!(
            (
                listed("s-1", &json!("skiff7")),
                listed("s-1", &json!(7)),
                listed("s-1", &json!(""))
            ),
            (Some("skiff7"), None, None),
            "a list's entry is one only where it's a string of the shape"
        );
        let list = json!(["skiff7", 7]);
        assert_eq!(
            (
                entries("s-1", Some(&list)).len(),
                entries("s-1", Some(&json!("skiff7"))).len(),
                entries("s-1", Some(&json!({"0": "skiff7"}))).len(),
                entries("s-1", None).len()
            ),
            (2, 0, 0, 0),
            "and addresses hold entries only where they're a list"
        );
        assert_eq!(
            capitals("\u{17f}kiff7"),
            "\u{17f}KIFF7",
            "its capitals are ASCII's, so the long s stays no S"
        );
    }

    #[test]
    fn what_a_presence_names_out_of_the_shape_is_read_as_what_is_said_of_it() {
        assert_eq!(
            (name_of("skiff7"), name_of("A-B")),
            (Ok("skiff7"), Err("\"A-B\"".to_owned())),
            "a name out of the shape is said as it's spelt"
        );
        assert_eq!(
            (
                entry_of(&json!("skiff7")),
                entry_of(&json!(7)),
                entry_of(&json!("")),
                entry_of(&json!("\u{17f}kiff"))
            ),
            (
                Ok("skiff7"),
                Err("a number".to_owned()),
                Err("\"\"".to_owned()),
                Err("\"\\u{17f}kiff\"".to_owned())
            ),
            "an entry that's no string, or an empty one, is said as any refused name is"
        );
        let list = json!(["skiff7"]);
        assert_eq!(
            (
                list_of(Some(&list)).map(<[Value]>::len),
                list_of(None).map(<[Value]>::len),
                list_of(Some(&Value::Null)).map(<[Value]>::len),
                list_of(Some(&json!("skiff7"))).map(<[Value]>::len),
                list_of(Some(&json!({"0": "skiff7"}))).map(<[Value]>::len)
            ),
            (
                Ok(1),
                Ok(0),
                Ok(0),
                Err("\"skiff7\" where a list goes".to_owned()),
                Err("a record where a list goes".to_owned())
            ),
            "and addresses that are no list are said, though ones left out aren't"
        );
        assert_eq!(
            (
                or_said("s-1", "addresses", Ok::<_, String>(7)),
                kept("s-1", "addresses", "")
            ),
            (Some(7), None),
            "what's read is kept, and an empty name is none with nothing to say"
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
    fn a_refused_name_is_said_once_by_its_session_and_field_spelt_whole() {
        let mut said = HashSet::new();
        assert_eq!(
            lines(&mut said, "s-1", "addresses", &shown(&json!(7))),
            [
                "agents: session \"s-1\"'s presence names a number in its addresses, which has \
              no address's shape, so it's read as naming none"
            ],
            "what's no string is said by its kind, under its session and field"
        );
        assert_eq!(
            lines(&mut said, "s-1", "addresses", &shown(&json!(""))),
            [
                "agents: session \"s-1\"'s presence names \"\" in its addresses, which has no \
              address's shape, so it's read as naming none"
            ],
            "an empty entry is said as the empty name it is"
        );
        assert_eq!(
            lines(&mut said, "s-1", "addresses", &shown(&json!(7))),
            Vec::<String>::new(),
            "and the same session, field and name again say nothing"
        );
        assert_eq!(
            (
                lines(&mut said, "s-2", "addresses", &shown(&json!(7))).len(),
                lines(&mut said, "s-1", "orchestratedBy", &shown(&json!(7))).len()
            ),
            (1, 1),
            "but another session's, or another field's, is said for itself"
        );
        let rest: Vec<_> = (said.len()..REFUSED_MOST)
            .map(|at| lines(&mut said, "s-1", "addresses", &spelt(&format!("odd {at}"))))
            .collect();
        assert_eq!(
            rest.last().map(|last| last.get(1).map(String::as_str)),
            Some(Some(
                "agents: that's the last such name said: 64 are, and any more go unsaid until \
                 this daemon starts again"
            )),
            "the last one said is followed by a line saying so"
        );
        assert_eq!(
            (
                rest.iter().filter(|said| said.len() == 2).count(),
                lines(&mut said, "s-3", "addresses", "\"more\"")
            ),
            (1, Vec::new()),
            "only the last is, and none past it says anything"
        );
    }

    #[test]
    fn a_name_is_shown_cut_first_with_what_no_face_draws_spelt_out() {
        assert_eq!(
            (
                spelt("\u{17f}kiff"),
                spelt("SKI\nFF"),
                spelt("SKIFF\u{200b}"),
                spelt("a\"b")
            ),
            (
                "\"\\u{17f}kiff\"".to_owned(),
                "\"SKI\\nFF\"".to_owned(),
                "\"SKIFF\\u{200b}\"".to_owned(),
                "\"a\\\"b\"".to_owned()
            ),
            "a long s, a line break, a letter of no width and a quote are each spelt out"
        );
        assert_eq!(
            (spelt(&"A".repeat(24)), spelt(&"A".repeat(30))),
            (
                format!("\"{}\"", "A".repeat(24)),
                format!("\"{}\" and on", "A".repeat(24))
            ),
            "one past twenty-four letters is cut there, whole in its quotes, and said to go on"
        );
        assert_eq!(
            [
                json!(null),
                json!(true),
                json!(7),
                json!(["A"]),
                json!({"0": "A"})
            ]
            .map(|odd| shown(&odd)),
            [
                "a null",
                "a true or false",
                "a number",
                "a list",
                "a record"
            ],
            "and what's no string is shown by its kind alone"
        );
    }

    #[test]
    fn an_ask_names_its_session_by_an_address_of_the_shape_or_says_which_it_lacks() {
        assert_eq!(
            asked_by("pause", &json!("skiff7")),
            Ok("SKIFF7".to_owned()),
            "one of the shape is taken in its capitals"
        );
        assert_eq!(
            asked_by("pause", &json!("SKIFF-1")),
            Err(
                "pause names \"SKIFF-1\", which has no address's shape, so it's for no session"
                    .to_owned()
            ),
            "a name given out of the shape is refused naming it"
        );
        assert_eq!(
            (
                asked_by("pause", &json!("\u{17f}kiff")),
                asked_by("pause", &json!(["SKIFF"]))
            ),
            (
                Err(
                    "pause names \"\\u{17f}kiff\", which has no address's shape, so it's for \
                     no session"
                        .to_owned()
                ),
                Err(
                    "pause names a list, which has no address's shape, so it's for no session"
                        .to_owned()
                )
            ),
            "a long s is spelt out, and what's no string is refused as out of the shape too"
        );
        assert_eq!(
            (
                asked_by("pause", &json!("")),
                asked_by("pause", &Value::Null)
            ),
            (
                Err("pause names the session it's for by its address".to_owned()),
                Err("pause names the session it's for by its address".to_owned())
            ),
            "and one left out is refused as left out"
        );
    }
}
