//! One ask as its file says it, `<id>.ask.json` in the asks folder, held
//! to the shape the release line is built to (the shape's version 1): an
//! item, the command it's for, the tree it runs in, the variable it's
//! given as, how long it may run, and who asked and why. A file of any
//! other shape is no ask, so nothing an ask file says reaches a row or a
//! command unchecked.
//!
//! An ask may say it was asked on another machine, by that machine's
//! name. Such an ask has no tree here: its command runs kept from this
//! machine's home, which is the releaser's to do. One that names a tree
//! all the same is no ask, so none is ever written that a releaser from
//! before such asks, which reads every ask as asked here, would run in
//! the tree it names: that releaser refuses an ask with no tree.
//!
//! An ask from another machine may instead have its command run there,
//! on the machine it names, in a tree of that machine's. It says so by
//! naming both the tree and `sealed_to`, the key of the session that
//! asked: nothing runs here on its yes, and the value is answered
//! sealed to that key (seal.rs). Neither is said without the other, nor
//! either without `from`, and its tree is an absolute path, since no
//! folder here stands for it to be read from, of a path's plain
//! characters alone, since the line says it as written beside the
//! machine's name and must read as nothing but a path. A releaser from before
//! such asks reads one as an ask that names a tree, which is no ask to
//! it, so none is run here that was written to run there.

use serde_json::{Value, json};

use crate::{seal, told};

/// Whether `byte` may stand in a tree another machine's ask names.
fn plain_there(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || b"/._-+@".contains(&byte)
}

/// The shape's version this reads.
pub const VERSION: u64 = 1;
/// How long an ask waits for an answer before it ends, in milliseconds.
pub const WAITS_MS: i64 = 600_000;
/// The longest a released command may run, in minutes.
pub const LONGEST_MINUTES: u64 = 30;

/// Variables a command's start reads before it reads its own, so a value
/// given as one of them would be read by what starts the command.
const NEVER_GIVEN: &[&str] = &["PATH", "HOME", "LANG", "BASH_ENV", "ENV", "SHELL"];

/// The longest a machine's name may be, as a host's label is.
const LONGEST_MACHINE: usize = 63;

/// An ask, read and checked.
#[derive(Clone, Debug, PartialEq)]
pub struct Ask {
    pub id: String,
    pub asked_ms: i64,
    pub session: String,
    /// The quest's id and title, when the session holds one.
    pub quest: Option<(String, String)>,
    pub item: String,
    pub why: String,
    pub argv: Vec<String>,
    /// The folder it runs in: on this machine, or on the machine it
    /// was asked on where its value is sealed to go there; empty where
    /// it was asked on another machine and runs here, kept apart.
    pub tree: String,
    pub given: String,
    pub minutes: u64,
    /// The machine it was asked on, where that isn't this one.
    pub from: Option<String>,
    /// The key its value is sealed to, where its command runs on the
    /// machine it was asked on and nothing runs here: that session's
    /// public key, as its file says it.
    pub sealed_to: Option<String>,
}

/// Whether `name` can name a machine on a line Joel reads: a host's
/// label, its letters, digits, hyphens and dots alone, so no name reads
/// as more words of the line or as another's.
pub fn names_a_machine(name: &str) -> bool {
    let plain = |byte: u8| byte.is_ascii_alphanumeric();
    (1..=LONGEST_MACHINE).contains(&name.len())
        && name
            .bytes()
            .all(|byte| plain(byte) || b"-.".contains(&byte))
        && name.bytes().next().is_some_and(plain)
        && name.bytes().last().is_some_and(plain)
}

/// Whether a file's name is an ask's, and its id if so: 32 lowercase hex
/// characters, then `.ask.json`.
pub fn id_of(name: &str) -> Option<&str> {
    let id = name.strip_suffix(".ask.json")?;
    (id.len() == 32
        && id
            .bytes()
            .all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f')))
    .then_some(id)
}

/// Whether a variable's name may carry a value: capitals, digits and
/// underscores, not starting with a digit, and none a command's start
/// reads.
pub fn may_be_given(name: &str) -> bool {
    let mut bytes = name.bytes();
    let first = bytes.next();
    matches!(first, Some(b'A'..=b'Z' | b'_'))
        && name.len() <= 64
        && bytes.all(|byte| matches!(byte, b'A'..=b'Z' | b'0'..=b'9' | b'_'))
        && !NEVER_GIVEN.contains(&name)
        && !name.starts_with("LD_")
}

impl Ask {
    /// The ask a file's text says, under the id its name gives, or why it
    /// isn't one.
    ///
    /// # Errors
    ///
    /// Where the text isn't JSON, or isn't the shape's version 1.
    pub fn read(id: &str, text: &str) -> Result<Ask, String> {
        let said: Value = serde_json::from_str(text).map_err(|why| why.to_string())?;
        let text_of = |field: &str| {
            said[field]
                .as_str()
                .map(str::to_owned)
                .ok_or_else(|| format!("no {field}"))
        };
        if said["version"].as_u64() != Some(VERSION) {
            return Err("not version 1".to_owned());
        }
        if said["id"].as_str() != Some(id) {
            return Err("its id isn't its file's".to_owned());
        }
        let quest = match &said["quest"] {
            Value::Null => None,
            quest => Some((
                quest["id"].as_str().ok_or("a hypha with no id")?.to_owned(),
                quest["title"]
                    .as_str()
                    .ok_or("a hypha with no title")?
                    .to_owned(),
            )),
        };
        let argv: Vec<String> = said["argv"]
            .as_array()
            .ok_or("no argv")?
            .iter()
            .map(|word| {
                word.as_str()
                    .map(str::to_owned)
                    .ok_or("an argv word not text")
            })
            .collect::<Result<_, _>>()?;
        if argv.is_empty() {
            return Err("an empty argv".to_owned());
        }
        let given = text_of("given")?;
        if !may_be_given(&given) {
            // The name is its asker's to write at any length and in
            // any words, and this is said back to it in its ask's
            // answer, to the launcher at a yes, and on the journal's
            // line for the refusal. In quotes, nothing of the
            // asker's stands outside a pair on that line, so its
            // words can't read there as the engine's own about
            // another ask. A search of the journal for the words of
            // a release still finds them inside the quotes: one
            // that begins at an ask's id doesn't (two councils,
            // 2026-12-13).
            return Err(format!(
                "{} can't carry a value",
                told::quoted(&given, told::MOST_NAME)
            ));
        }
        let minutes = said["minutes"].as_u64().ok_or("no minutes")?;
        if !(1..=LONGEST_MINUTES).contains(&minutes) {
            return Err(format!(
                "{minutes} minutes is outside 1 to {LONGEST_MINUTES}"
            ));
        }
        let from = match &said["from"] {
            Value::Null => None,
            Value::String(machine) if names_a_machine(machine) => Some(machine.clone()),
            _ => return Err("a from that names no machine".to_owned()),
        };
        let sealed_to = match (&said["sealed_to"], &from) {
            (Value::Null, _) => None,
            (_, None) => return Err("a sealed_to on an ask from this machine".to_owned()),
            (Value::String(key), Some(_)) if seal::key_of(key).is_some() => Some(key.clone()),
            _ => return Err("a sealed_to that is no key".to_owned()),
        };
        // An ask from another machine names no tree here, and one whose
        // value is sealed to go there names the tree it runs in there.
        let tree = match (&from, &sealed_to) {
            (Some(_), None) if said["tree"].is_null() => String::new(),
            (Some(_), None) => {
                return Err("a tree named by an ask from another machine".to_owned());
            }
            (Some(_), Some(_)) => match said["tree"].as_str() {
                Some(tree) if !tree.starts_with('/') => {
                    return Err("a tree on another machine that is no absolute path".to_owned());
                }
                // The line says this tree as written, ahead of the
                // machine's name, and nothing here can read it: a
                // space or a brace in it could read as more of the
                // line, as another machine's name.
                Some(tree) if tree.len() > 1024 || !tree.bytes().all(plain_there) => {
                    return Err("a tree on another machine that holds more than letters, \
                                digits and /._-+@, or more than 1024 bytes"
                        .to_owned());
                }
                Some(tree) => tree.to_owned(),
                None => return Err("a sealed_to with no tree to run in".to_owned()),
            },
            (None, _) => text_of("tree")?,
        };
        Ok(Ask {
            id: id.to_owned(),
            asked_ms: said["asked_ms"].as_i64().ok_or("no asked_ms")?,
            session: text_of("session")?,
            quest,
            item: text_of("item")?,
            why: text_of("why")?,
            argv,
            tree,
            given,
            minutes,
            from,
            sealed_to,
        })
    }

    /// The machine its command runs on and the key its value is sealed
    /// to, where it runs on the machine it was asked on.
    pub fn sealed(&self) -> Option<(&str, &str)> {
        Some((self.from.as_deref()?, self.sealed_to.as_deref()?))
    }

    /// The ask as its file says it; one asked here says no `from`, as
    /// every ask did before one could, and one from another machine
    /// says no `tree`, as its file must to be read as an ask, unless
    /// it says `sealed_to` with it.
    pub fn said(&self) -> Value {
        let mut said = json!({
            "version": VERSION, "id": self.id, "asked_ms": self.asked_ms,
            "session": self.session,
            "quest": self.quest.as_ref().map(|(id, title)| json!({"id": id, "title": title})),
            "item": self.item, "why": self.why, "argv": self.argv,
            "given": self.given, "minutes": self.minutes,
        });
        match (&self.from, &self.sealed_to) {
            (Some(machine), None) => said["from"] = json!(machine),
            (Some(machine), Some(key)) => {
                said["from"] = json!(machine);
                said["tree"] = json!(self.tree);
                said["sealed_to"] = json!(key);
            }
            (None, _) => said["tree"] = json!(self.tree),
        }
        said
    }

    /// When it ends unanswered.
    pub fn ends_ms(&self) -> i64 {
        self.asked_ms + WAITS_MS
    }

    /// Whether it's still waiting at `now_ms`: not asked in the future, and
    /// not past its end.
    pub fn waits_at(&self, now_ms: i64) -> bool {
        self.asked_ms <= now_ms && now_ms < self.ends_ms()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ID: &str = "3f0c9e2a7b5d41e8a6c2f9d01b7e4a35";

    fn said() -> Value {
        json!({
            "version": 1, "id": ID, "asked_ms": 1_000, "session": "S1",
            "quest": {"id": "Q-1", "title": "Try the line"},
            "item": "op://Private/Release Test/password",
            "why": "To try the line.", "argv": ["secret-asks", "received"],
            "tree": "/tmp/tree", "given": "RELEASED", "minutes": 1,
        })
    }

    #[test]
    fn an_ask_reads_back_as_it_was_said() {
        let ask = Ask::read(ID, &said().to_string()).expect("the ask reads");
        assert_eq!(ask.said(), said(), "the ask didn't read back as said");
    }

    #[test]
    fn only_an_asks_name_is_one() {
        assert_eq!(
            id_of(&format!("{ID}.ask.json")),
            Some(ID),
            "an ask's name was missed"
        );
        assert_eq!(
            id_of(&format!("{ID}.answer.json")),
            None,
            "an answer was taken as an ask"
        );
        assert_eq!(
            id_of("3F0C.ask.json"),
            None,
            "a short or capital id was taken"
        );
        assert_eq!(id_of("../x.ask.json"), None, "a path was taken as an id");
    }

    #[test]
    fn a_value_is_never_given_as_what_a_start_reads() {
        for name in ["PATH", "LD_PRELOAD", "BASH_ENV", "lower", "1ST", "A-B", ""] {
            assert!(!may_be_given(name), "{name} was allowed to carry a value");
        }
        assert!(may_be_given("PACKAGE_TOKEN"), "a plain name was refused");
    }

    #[test]
    fn a_file_off_the_shape_is_no_ask() {
        let mut other = said();
        other["id"] = json!("0".repeat(32));
        assert!(
            Ask::read(ID, &other.to_string()).is_err(),
            "a mismatched id was read"
        );
        let mut long = said();
        long["minutes"] = json!(31);
        assert!(
            Ask::read(ID, &long.to_string()).is_err(),
            "31 minutes was read"
        );
        let mut given = said();
        given["given"] = json!("LD_PRELOAD");
        assert!(
            Ask::read(ID, &given.to_string()).is_err(),
            "LD_PRELOAD was read"
        );
    }

    #[test]
    fn an_ask_from_another_machine_names_it_and_has_no_tree_here() {
        let mut elsewhere = said();
        elsewhere["from"] = json!("room-8.example");
        // One naming a tree is what a releaser from before such asks
        // would run there, so it is no ask at all.
        assert_eq!(
            Ask::read(ID, &elsewhere.to_string()).err().as_deref(),
            Some("a tree named by an ask from another machine")
        );
        elsewhere.as_object_mut().unwrap().remove("tree");
        let ask = Ask::read(ID, &elsewhere.to_string()).expect("the ask reads");
        assert_eq!(ask.from.as_deref(), Some("room-8.example"));
        assert_eq!(ask.tree, "", "it was given a tree");
        assert_eq!(ask.said(), elsewhere, "it didn't read back as said");
        let here = Ask::read(ID, &said().to_string()).expect("the ask reads");
        assert_eq!(here.from, None);
    }

    /// An X25519 public key as an ask says one (RFC 9180, A.2.1's).
    const KEY: &str = "QxDul9iMwfCIpVdsd6sM9cOseX89lROcbIS1QpxZZio";

    #[test]
    fn an_ask_sealed_to_run_on_its_own_machine_names_its_tree_there_and_its_key() {
        let mut there = said();
        there["from"] = json!("room-8.example");
        there["tree"] = json!("/rooms/trees/core");
        there["sealed_to"] = json!(KEY);
        let ask = Ask::read(ID, &there.to_string()).expect("the ask reads");
        assert_eq!(ask.sealed(), Some(("room-8.example", KEY)));
        assert_eq!(ask.tree, "/rooms/trees/core", "its tree there was dropped");
        assert_eq!(ask.said(), there, "it didn't read back as said");
        // Neither a tree nor a key without the other, neither without
        // the machine, and the tree whole from that machine's root.
        let without = |field: &str| {
            let mut less = there.clone();
            less.as_object_mut().unwrap().remove(field);
            Ask::read(ID, &less.to_string()).err()
        };
        assert_eq!(
            without("sealed_to").as_deref(),
            Some("a tree named by an ask from another machine")
        );
        assert_eq!(
            without("tree").as_deref(),
            Some("a sealed_to with no tree to run in")
        );
        assert_eq!(
            without("from").as_deref(),
            Some("a sealed_to on an ask from this machine")
        );
        let mut relative = there.clone();
        relative["tree"] = json!("trees/core");
        assert_eq!(
            Ask::read(ID, &relative.to_string()).err().as_deref(),
            Some("a tree on another machine that is no absolute path")
        );
        // A tree that could read as more of the line is no tree.
        let long = format!("/{}", "a".repeat(1024));
        for tree in [
            "/trees/core on kiln-shed",
            "/trees/{machine}",
            "/trees/core\n",
            "/trees/caf\u{e9}",
            "/trees/'core'",
            long.as_str(),
        ] {
            let mut odd = there.clone();
            odd["tree"] = json!(tree);
            assert_eq!(
                Ask::read(ID, &odd.to_string()).err().as_deref(),
                Some(
                    "a tree on another machine that holds more than letters, digits and \
                     /._-+@, or more than 1024 bytes"
                ),
                "the tree {tree:?}"
            );
        }
        let mut plain = there.clone();
        plain["tree"] = json!("/rooms/trees/core.nix/.worktrees/a_b-c+d@e");
        assert!(Ask::read(ID, &plain.to_string()).is_ok(), "a plain tree");
        for key in [
            json!(""),
            json!(&KEY[1..]),
            json!(format!("{KEY}=")),
            json!(8),
        ] {
            let mut keyed = there.clone();
            keyed["sealed_to"] = key.clone();
            assert_eq!(
                Ask::read(ID, &keyed.to_string()).err().as_deref(),
                Some("a sealed_to that is no key"),
                "{key} was read as a key"
            );
        }
        let here = Ask::read(ID, &said().to_string()).expect("the ask reads");
        assert_eq!(here.sealed(), None, "an ask from here was sealed");
    }

    #[test]
    fn a_from_that_could_read_as_more_of_the_line_is_no_ask() {
        let long = "m".repeat(64);
        for machine in [
            json!(""),
            json!("room 8"),
            json!("room-8 \u{b7} S1"),
            json!("-room"),
            json!("room."),
            json!("r\u{43e}om"),
            json!(long),
            json!(8),
            json!(["room-8"]),
        ] {
            let mut elsewhere = said();
            elsewhere.as_object_mut().unwrap().remove("tree");
            elsewhere["from"] = machine.clone();
            assert_eq!(
                Ask::read(ID, &elsewhere.to_string()).err().as_deref(),
                Some("a from that names no machine"),
                "{machine} was read as a machine's name"
            );
        }
    }

    #[test]
    fn an_ask_waits_ten_minutes_from_when_it_was_asked() {
        let ask = Ask::read(ID, &said().to_string()).expect("the ask reads");
        assert!(!ask.waits_at(999), "an ask from the future waited");
        assert!(ask.waits_at(1_000), "a fresh ask didn't wait");
        assert!(!ask.waits_at(601_000), "an ask past ten minutes waited");
    }
}
