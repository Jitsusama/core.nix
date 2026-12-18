//! What a round that ended hands the next: the tests it left failed
//! or that no builder took, those still running behind it, and what
//! it left unpassed of a folder's gate (`folded.rs`).
//!
//! A round's base is the head of the round before it, whatever that
//! round came to, so each round runs what main moved since and is no
//! wider for a red before it. What that round left red would then run
//! again only where a merge moves it, and a red main could pass round
//! after round. So each is kept here, in `handed.json`, and the next
//! round runs it at its own head beside what moved: one still red is
//! red at that head, and one that passes there is mended.
//!
//! A test handed so runs in its round, never behind it, and where it
//! fails again no merge is searched for a second time: what broke it
//! lies before the round that handed it, whose own search began where
//! it first failed. One no builder took has no search yet, so it
//! keeps the base of the round it first belonged to, and a search for
//! it begins there.
//!
//! A test behind its round ends after the round does. It is kept by
//! the head it runs at until the record says how it ended there: a
//! pass lets it go, two failures hand it to the round that reads
//! them, and until either it is carried from round to round and run
//! nowhere twice.
//!
//! The file is written as a round ends, before its head becomes the
//! base, and stands until the next round ends. A round cut short, as
//! by a restart, is begun again with the whole of what it was handed,
//! so nothing is taken as judged that didn't end. A build from before
//! 18 December left no file, and its state is taken up as it stands,
//! with nothing handed.
//!
//! Not handed: a test that stalled twice, which runs again once what
//! it builds changes, since a builder that hangs on it would hang
//! again; and a test main keeps out, which fails no round.

use std::fs;
use std::io::ErrorKind;
use std::path::PathBuf;

use serde_json::{Value, json};

use super::folded::Left;
use super::settling::Settler;
use super::{FAILURES, STALLS, World};
use crate::state::{Ran, State, now, short};

/// A test a round that ended left for the next to run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Test {
    pub name: String,
    /// The base of the round it first belonged to, where a search for
    /// what broke it begins.
    pub since: String,
    /// Whether it failed twice at a head a round ran it at, so its
    /// merge was searched for from there.
    pub red: bool,
}

/// A test that runs behind the round at `from`, of which nothing is
/// heard yet.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Behind {
    pub name: String,
    pub from: String,
    /// The base of that round.
    pub since: String,
}

/// What a round that ended hands the next.
#[derive(Debug, Default, PartialEq, Eq)]
pub(super) struct Handed {
    pub tests: Vec<Test>,
    pub behind: Vec<Behind>,
    /// What it left unpassed of each folder's gate.
    pub gates: Vec<Left>,
}

impl Handed {
    /// The test handed by `name`, if one is.
    pub(super) fn test(&self, name: &str) -> Option<&Test> {
        self.tests.iter().find(|test| test.name == name)
    }

    /// Whether `name` is handed as red already, so its failure here
    /// is searched for no merge.
    pub(super) fn red(&self, name: &str) -> bool {
        self.test(name).is_some_and(|test| test.red)
    }

    /// The base a search for what broke `name` begins at: the one it
    /// was handed with, or `base`, the round's own.
    pub(super) fn since<'a>(&'a self, name: &str, base: &'a str) -> &'a str {
        self.test(name).map_or(base, |test| test.since.as_str())
    }

    /// What the round that was handed this, and compared `head` with
    /// `base`, hands on before its own tests are counted: what it
    /// left unpassed of the `gates`, and each test `behind` it, unheard
    /// as it ends, beside those still unheard behind earlier rounds.
    pub(super) fn onward(
        &self,
        (base, head): (&str, &str),
        behind: &[String],
        gates: Vec<Left>,
    ) -> Self {
        let trails = behind.iter().map(|test| Behind {
            name: test.clone(),
            from: head.to_owned(),
            since: base.to_owned(),
        });
        Self {
            tests: Vec::new(),
            behind: self.behind.iter().cloned().chain(trails).collect(),
            gates,
        }
    }

    /// `name` as the round that was handed this, whose base is `base`,
    /// leaves it to the next: `red` where it failed twice there, and
    /// red still where it was handed so and no builder took it.
    pub(super) fn left(&self, name: &str, base: &str, red: bool) -> Test {
        Test {
            name: name.to_owned(),
            since: self.since(name, base).to_owned(),
            red: red || self.red(name),
        }
    }

    /// `tests`, a round's own, and after them each test it is handed
    /// that isn't among them.
    pub(super) fn beside(&self, mut tests: Vec<String>) -> Vec<String> {
        for test in &self.tests {
            if !tests.contains(&test.name) {
                tests.push(test.name.clone());
            }
        }
        tests
    }
}

fn path(state: &State) -> PathBuf {
    state.root.join("handed.json")
}

/// What the file holds, as `written` there: none where a part of it
/// reads as anything but what `keep` writes.
fn held(written: &str) -> Option<Handed> {
    let kept: Value = serde_json::from_str(written).ok()?;
    let word = |of: &Value, key: &str| of[key].as_str().map(str::to_owned);
    let test = |one: &Value| {
        Some(Test {
            name: word(one, "test")?,
            since: word(one, "since")?,
            red: one["red"].as_bool()?,
        })
    };
    let behind = |one: &Value| {
        Some(Behind {
            name: word(one, "test")?,
            from: word(one, "from")?,
            since: word(one, "since")?,
        })
    };
    let gate = |one: &Value| {
        let names = one["names"].as_array()?.iter();
        Some(Left {
            folder: word(one, "folder")?,
            since: word(one, "since")?,
            names: names
                .map(|name| name.as_str().map(str::to_owned))
                .collect::<Option<_>>()?,
        })
    };
    let each = |key: &str| kept[key].as_array().map(|listed| listed.iter());
    Some(Handed {
        tests: each("tests")?.map(test).collect::<Option<_>>()?,
        behind: each("behind")?.map(behind).collect::<Option<_>>()?,
        gates: each("gates")?.map(gate).collect::<Option<_>>()?,
    })
}

/// What the round before left in the file: nothing where it left no
/// file. A file that doesn't read hands nothing either, which is said,
/// since a red it held then runs again only once a merge moves it.
pub(super) fn read(state: &State) -> Handed {
    let unread = |why: &str| {
        state.say(&format!(
            "this round runs only what main moved, and nothing the round before left red: \
             handed.json doesn't read ({why}); a test left red runs again at the first \
             head a merge moves it at, and green.json keeps it as broken until then"
        ));
        Handed::default()
    };
    match fs::read_to_string(path(state)) {
        Ok(text) => held(&text).unwrap_or_else(|| unread("it isn't what the net writes there")),
        Err(error) if error.kind() == ErrorKind::NotFound => Handed::default(),
        Err(error) => unread(&error.to_string()),
    }
}

/// Keep what the round that ended at `head` hands the next, in the
/// place of what it was handed itself: no file where it hands nothing.
pub(super) fn keep(state: &State, head: &str, handed: &Handed) -> Result<(), String> {
    let kept = path(state);
    if handed == &Handed::default() {
        return match fs::remove_file(&kept) {
            Err(error) if error.kind() != ErrorKind::NotFound => {
                Err(format!("letting go of {}: {error}", kept.display()))
            }
            _ => Ok(()),
        };
    }
    let tests: Vec<Value> = handed
        .tests
        .iter()
        .map(|test| json!({ "test": test.name, "since": test.since, "red": test.red }))
        .collect();
    let behind: Vec<Value> = handed
        .behind
        .iter()
        .map(|test| json!({ "test": test.name, "from": test.from, "since": test.since }))
        .collect();
    let gates: Vec<Value> = handed
        .gates
        .iter()
        .map(|gate| json!({ "folder": gate.folder, "since": gate.since, "names": gate.names }))
        .collect();
    let written = json!({
        "from": head, "tests": tests, "behind": behind, "gates": gates, "at": now(),
    });
    let whole = serde_json::to_string_pretty(&written).map_err(|error| error.to_string())?;
    if !(tests.is_empty() && gates.is_empty()) {
        state.say(&format!(
            "{} hands the next round {} tests it left red or unrun and {} folders' gates \
             it left unpassed, to run at that round's head beside what main moves",
            short(head),
            tests.len(),
            gates.len()
        ));
    }
    crate::whole::write(&kept, &(whole + "\n"))
}

/// How a test behind its round stands by the record of the head it
/// runs at.
enum Heard {
    Passed,
    Failed,
    Stalled,
    Nothing,
}

fn heard(state: &State, behind: &Behind) -> Heard {
    let runs = state.runs(&behind.from, &behind.name);
    let count = |kind: Ran| runs.iter().filter(|&&ran| ran == kind).count();
    if count(Ran::Passed) > 0 {
        Heard::Passed
    } else if count(Ran::Failed) >= FAILURES {
        Heard::Failed
    } else if count(Ran::Stalled) >= STALLS {
        Heard::Stalled
    } else {
        Heard::Nothing
    }
}

/// What the round at `head` takes of what the round before handed
/// it: the tests to run there, the tests still unheard behind an
/// earlier round, and the gates' names as they were left.
///
/// Of a test behind an earlier round: one of `moved`, the round's own
/// tests, is judged by this round and carried no further; one that
/// passed or stalled twice where it ran is let go; one that failed
/// twice there is run here; one with nothing heard is carried on
/// while a job for it is kept, and run here where none is.
///
/// Of the tests to run: one that was red and is among `moved` is the
/// round's own again, judged as a moved test is; one main keeps out
/// at `head` (`kept_out`), or has no check of there, can't be red
/// there, the second asked of a builder once for them all.
pub(super) fn taken(
    (world, state): (&dyn World, &State),
    settler: &Settler,
    head: &str,
    (moved, kept_out): (&[String], &[String]),
) -> Result<Handed, String> {
    let handed = read(state);
    let mut tests: Vec<Test> = handed.tests;
    tests.retain(|test| !(test.red && moved.contains(&test.name)));
    let mut behind = Vec::new();
    for test in handed.behind {
        if moved.contains(&test.name) {
            continue;
        }
        let red = match heard(state, &test) {
            Heard::Passed | Heard::Stalled => continue,
            Heard::Nothing if settler.keeps(&test.name) => {
                behind.push(test);
                continue;
            }
            Heard::Failed => true,
            Heard::Nothing => false,
        };
        tests.push(Test {
            name: test.name,
            since: test.since,
            red,
        });
    }
    tests.retain(|test| !kept_out.contains(&test.name));
    let asked: Vec<String> = tests.iter().map(|test| test.name.clone()).collect();
    if !asked.is_empty() {
        let lacks = world.lacking(head, &asked)?;
        tests.retain(|test| !lacks.contains(&test.name));
    }
    Ok(Handed {
        tests,
        behind,
        gates: handed.gates,
    })
}
