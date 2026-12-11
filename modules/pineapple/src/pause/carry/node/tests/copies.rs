//! The copies a node is handed, as the makers of a stop's record
//! give them, held to the file the mycelium core locks is shown
//! (`pineapple-hands-a-node-copies-its-client-takes` in checks.nix).
//! A node's client refuses a record with a field it doesn't keep, and
//! pineapple's tests ask a stand-in, so a record that gained a field
//! a copy carries would be refused by every room with every case
//! here green. The two halves meet at the file: this case fails
//! where a maker's copy is no line of it, or a field a copy may
//! carry is in no line, and the check fails where the locked client
//! takes a line of it as no record. A copy carries only the fields
//! `COPIED` names, so the makers differ in what each holds and how:
//! the press's record, a stop heard, each resumed, a stop of Joel's
//! making by his press on the alert of a saying whose line holds the
//! least one can, a stop reaching in every way a reach is written,
//! words cut at their most
//! bytes, the bare copy of a stop kept here no longer, and a stop of
//! Joel's heard after he resumed it, which is marked resumed by
//! another hand than the command's (`as_left` in src/resume.rs).

use std::fs;
use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use super::super::{Act, COPIED, Reached, WORDS_MOST, asked};
use crate::decide::{Decision, Reply, Tell};
use crate::judge::Verdict;
use crate::record::{self, Source};
use crate::scope::Target;
use crate::vocabulary::Words;
use crate::{acts, pause, resume};

/// What the locked client is shown, a copy a line.
const COPIES: &str = include_str!("../../../../../kept-copies.jsonl");

/// The words it is asked with ahead of each copy, which the check's
/// script (takes-each-kept-copy.sh) reads and hands as they stand.
const WORDS: &str = include_str!("../../../../../kept-copies-words.txt");

/// When each stop here was said and heard, in milliseconds.
const AT: u64 = 1_765_400_000_000;

/// When each was resumed.
const RESUMED: u64 = AT + 60_000;

/// When each copy was sent.
const SENT: u64 = AT + 61_000;

/// A stop of Joel's said in Slack at `said_at`, in seconds, and heard
/// at `at`, live, that reaches `reaches`. None is made in shadow: the
/// carrier gives no node a stop in shadow (src/pause/carry/kept.rs).
fn heard(key: &str, reaches: Vec<Target>, (said_at, at): (&str, u64)) -> Value {
    let source = Source {
        key,
        thread: "slack:C1:1.0",
        link: "https://example.slack.com/archives/C1/p2",
        author: "U0OTHER001",
        text: "pineapple, stop it's all \"gone\" wrong\nnow",
        said_at,
    };
    let decision = Decision {
        verdict: Verdict::Stop,
        by_joel: true,
        reaches,
        fell_back: false,
        would_reach: Vec::new(),
        would_fall_back: false,
        tell: Tell::Loud,
        reply: Reply::WhatStopped,
    };
    record::stop(&source, &decision, at, false)
}

/// The way a reach is written that comes after `reach`, so that each
/// (src/scope.rs) is come to once from everything, and none after the
/// last. It has an arm for each way and none for any other, so a way
/// that joins `Target` builds nothing here until it is given its
/// place in the line, and with it a place in what the locked client
/// is shown.
fn after(reach: &Target) -> Option<Target> {
    let repo = || Some("owner/name".to_owned());
    let name = || "a/branch".to_owned();
    Some(match reach {
        Target::Everything => Target::Pr {
            repo: repo(),
            number: 12,
        },
        Target::Pr { repo: Some(_), .. } => Target::Pr {
            repo: None,
            number: 12,
        },
        Target::Pr { repo: None, .. } => Target::Branch {
            repo: repo(),
            name: name(),
        },
        Target::Branch { repo: Some(_), .. } => Target::Branch {
            repo: None,
            name: name(),
        },
        Target::Branch { repo: None, .. } => Target::Repo("owner/name".to_owned()),
        Target::Repo(_) => Target::Realm("work".to_owned()),
        Target::Realm(_) => Target::Quest("QEST-1".to_owned()),
        Target::Quest(_) => Target::Named("a lane".to_owned()),
        Target::Named(_) => Target::ThisPr,
        Target::ThisPr => Target::ThisBranch,
        Target::ThisBranch => Target::ThisRepo,
        Target::ThisRepo => Target::ThisQuest,
        Target::ThisQuest => return None,
    })
}

/// Each way a reach is written, but everything.
fn each_reach() -> Vec<Target> {
    std::iter::successors(after(&Target::Everything), after).collect()
}

/// A stop of Joel's said when the others were heard and heard only
/// after a resume of his kept beside `stops`, which names it: marked
/// as left, by no command.
fn heard_late(stops: &Path) -> Value {
    let said_at = format!("{}.0", AT / 1000);
    let everything = vec![Target::Everything];
    let late = heard("slack:C1:5.0", everything, (&said_at, RESUMED + 1));
    let late = resume::as_left(stops, late);
    assert!(
        late["resumed"].is_object(),
        "a stop of Joel's heard after a resume of his that names it is marked \
         resumed as it is kept: {late}"
    );
    late
}

/// A stop of Joel's making, by his press on the alert of a saying
/// waved through whose line under `state` holds the least a line can:
/// its key, its verdict and when it was heard, and no text, link or
/// author. The record is read back as the press kept it.
fn pressed_on_the_least(state: &Path) -> Value {
    let key = "slack:C1:4.0";
    let line = json!({"key": key, "verdict": "waved:joke", "heard_at": AT, "shadow": false});
    record::append(&state.join("decisions.jsonl"), &line).expect("a decision is written");
    let ask = json!({"ask": "stop", "key": format!("pineapple:joke:{key}")});
    acts::press(state, &ask, AT, &Words::default()).expect("the press makes a stop");
    let file = state
        .join("stops")
        .join(format!("{}.json", record::file_name(key)));
    let read = fs::read_to_string(file).expect("the stop the press made is read back");
    serde_json::from_str(&read).expect("it holds a record")
}

/// A scratch state folder made new, holding a folder of stops. It is
/// never taken as found: stops are resumed through it, so one found
/// there that couldn't be removed, which is another's, fails the
/// case before anything is.
fn scratch() -> PathBuf {
    let state = std::env::temp_dir().join(format!("pineapple-kept-copies-{}", std::process::id()));
    let _ = fs::remove_dir_all(&state);
    fs::create_dir(&state).unwrap_or_else(|why| {
        panic!(
            "a scratch folder of this case's own is made new at {}: one found there \
             that couldn't be removed is another's, and nothing is resumed through \
             it: {why}",
            state.display()
        )
    });
    fs::create_dir(state.join("stops")).expect("a scratch folder is made");
    state
}

/// Fails unless `words`, an act's as the carrier asks it, are those
/// the check's script hands the locked client ahead of a copy.
fn asked_by_the_files_words(words: &[String]) {
    // The carrier's words, less the copy it hands last.
    let asks = &words[..words.len() - 1];
    assert_eq!(
        WORDS,
        format!("{}\n", asks.join(" ")),
        "kept-copies-words.txt holds the carrier's own words for a room in a realm, \
         on one line with a blank between each, which the check's script hands the \
         locked client ahead of each copy: where they change here that file changes \
         with them"
    );
    assert_eq!(
        WORDS.split_whitespace().collect::<Vec<_>>(),
        asks,
        "and no word of them holds a blank, so the script, which parts the line at \
         its blanks, hands each as the carrier does"
    );
}

#[test]
fn each_copy_a_node_is_handed_is_a_line_of_what_the_locked_client_is_shown() {
    let state = scratch();
    let stops = state.join("stops");
    let room = Reached {
        machine: "room".to_owned(),
        realm: Some("nowhere".to_owned()),
        asked: true,
    };
    let name = |record: &Value| record::file_name(record["id"].as_str().expect("an id"));
    let handed = |act: Act<'_>, name: &str| asked(act, name, &room, SENT);
    let kept = |record: &Value| handed(Act::Keep(record), &name(record));
    // Kept as a stop is and resumed as the command resumes it.
    let resumed = |record: &Value, scope: &str| -> Value {
        let file = stops.join(format!("{}.json", name(record)));
        fs::write(&file, record.to_string()).expect("the record is kept");
        resume::resume(&stops, scope, RESUMED, "joel").expect("the stop is resumed");
        let read = fs::read_to_string(&file).expect("the record is read back");
        serde_json::from_str(&read).expect("it holds a record")
    };
    let pressed = pause::record(&pause::id(AT), "here", AT);
    let said = heard("slack:C1:2.0", vec![Target::Everything], ("2.0", AT));
    let narrow = heard("slack:C1:3.0", each_reach(), ("2.0", AT));
    // A character JSON writes in six bytes, the most a cut can come to.
    let mut long = pressed.clone();
    long["words"] = json!("\u{1}".repeat(WORDS_MOST + 1));
    let unpressed = resumed(&pressed, "all");
    let unsaid = resumed(&said, "slack:C1:2.0");
    // Made past both resumes, so neither is of it.
    let bare = pressed_on_the_least(&state);
    // Heard only after the resume of all above.
    let late = heard_late(&stops);
    let made = [
        ("a stop pressed here", kept(&pressed)),
        ("that stop resumed", kept(&unpressed)),
        ("a stop heard", kept(&said)),
        ("that stop resumed", kept(&unsaid)),
        ("a stop reaching in each way but everything", kept(&narrow)),
        ("a stop whose words are cut", kept(&long)),
        (
            "a stop Joel's press makes of a saying whose line holds the least",
            kept(&bare),
        ),
        (
            "the bare copy of a stop kept here no longer",
            handed(Act::End("here", RESUMED), &name(&pressed)),
        ),
        ("a stop heard after its resume", kept(&late)),
    ];
    let _ = fs::remove_dir_all(&state);

    for (_, words) in &made {
        asked_by_the_files_words(words);
    }
    let copies: Vec<&str> = made
        .iter()
        .map(|(_, words)| {
            words
                .last()
                .expect("a copy is the act's last word")
                .as_str()
        })
        .collect();
    let whole = copies.join("\n") + "\n";
    let lines: Vec<&str> = COPIES.lines().collect();
    for (at, (what, _)) in made.iter().enumerate() {
        assert_eq!(
            lines.get(at).copied(),
            Some(copies[at]),
            "line {} of kept-copies.jsonl is the copy of {what} as pineapple hands it \
             to a node: a maker whose copy changed has its line changed with it, so \
             the locked client is shown what a node is handed. The whole file as the \
             makers give it, each line as it is pasted:\n{whole}",
            at + 1
        );
    }
    assert_eq!(
        lines.len(),
        made.len(),
        "kept-copies.jsonl holds a line for each copy made here and no other"
    );
    let shown: Vec<Value> = lines
        .iter()
        .map(|line| serde_json::from_str(line).expect("a line is a copy"))
        .collect();
    for field in COPIED {
        assert!(
            shown.iter().any(|copy| !copy[field].is_null()),
            "a copy may carry `{field}`, which no line of kept-copies.jsonl holds as \
             anything, so the locked client is never shown it: a copy made from a \
             record that holds it joins the lines"
        );
    }
}
