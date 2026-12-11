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
//! making from an alert's row with nothing in the row, which gives
//! each field as nothing, a stop reaching in every way a reach is
//! written, words cut at their most bytes, and the bare copy of a
//! stop kept here no longer.

use std::fs;

use serde_json::{Value, json};

use super::super::{Act, COPIED, Reached, WORDS_MOST, asked};
use crate::decide::{Decision, Reply, Tell};
use crate::judge::Verdict;
use crate::record::{self, Source};
use crate::scope::Target;
use crate::{pause, resume};

/// What the locked client is shown, a copy a line.
const COPIES: &str = include_str!("../../../../../kept-copies.jsonl");

/// When each stop here was said and heard, in milliseconds.
const AT: u64 = 1_765_400_000_000;

/// When each was resumed.
const RESUMED: u64 = AT + 60_000;

/// When each copy was sent.
const SENT: u64 = AT + 61_000;

/// A stop heard in Slack that reaches `reaches`, live or in shadow.
fn heard(key: &str, reaches: Vec<Target>, shadow: bool) -> Value {
    let source = Source {
        key,
        thread: "slack:C1:1.0",
        link: "https://example.slack.com/archives/C1/p2",
        author: "U0OTHER001",
        text: "pineapple, stop it's all \"gone\" wrong\nnow",
        said_at: "2.0",
    };
    let decision = Decision {
        verdict: Verdict::Stop,
        by_joel: !shadow,
        reaches,
        fell_back: false,
        would_reach: Vec::new(),
        would_fall_back: false,
        tell: Tell::Loud,
        reply: Reply::WhatStopped,
    };
    record::stop(&source, &decision, AT, shadow)
}

/// Each way a reach is written (src/scope.rs), but everything.
fn each_reach() -> Vec<Target> {
    let repo = || Some("owner/name".to_owned());
    vec![
        Target::Pr {
            repo: repo(),
            number: 12,
        },
        Target::Pr {
            repo: None,
            number: 12,
        },
        Target::Branch {
            repo: repo(),
            name: "a/branch".to_owned(),
        },
        Target::Branch {
            repo: None,
            name: "a/branch".to_owned(),
        },
        Target::Repo("owner/name".to_owned()),
        Target::Realm("work".to_owned()),
        Target::Quest("QEST-1".to_owned()),
        Target::Named("a lane".to_owned()),
        Target::ThisPr,
        Target::ThisBranch,
        Target::ThisRepo,
        Target::ThisQuest,
    ]
}

#[test]
fn each_copy_a_node_is_handed_is_a_line_of_what_the_locked_client_is_shown() {
    let stops = std::env::temp_dir()
        .join(format!("pineapple-kept-copies-{}", std::process::id()))
        .join("stops");
    let _ = fs::remove_dir_all(&stops);
    fs::create_dir_all(&stops).expect("a scratch folder is made");
    let room = Reached {
        machine: "room".to_owned(),
        realm: Some("work".to_owned()),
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
    let said = heard("slack:C1:2.0", vec![Target::Everything], false);
    let narrow = heard("slack:C1:3.0", each_reach(), false);
    // A character JSON writes in six bytes, the most a cut can come to.
    let mut long = pressed.clone();
    long["words"] = json!("\u{1}".repeat(WORDS_MOST + 1));
    let bare = crate::acts::stopped(&json!({"saying": "slack:C1:4.0"}), &Value::Null, AT);
    let made = [
        ("a stop pressed here", kept(&pressed)),
        ("that stop resumed", kept(&resumed(&pressed, "all"))),
        ("a stop heard", kept(&said)),
        ("that stop resumed", kept(&resumed(&said, "slack:C1:2.0"))),
        ("a stop reaching in each way but everything", kept(&narrow)),
        ("a stop whose words are cut", kept(&long)),
        ("a stop made from a row that holds nothing", kept(&bare)),
        (
            "the bare copy of a stop kept here no longer",
            handed(Act::End("here", RESUMED), &name(&pressed)),
        ),
    ];
    let _ = fs::remove_dir_all(stops.parent().expect("the scratch folder"));

    for (_, words) in &made {
        assert_eq!(
            words[..words.len() - 1],
            ["stops", "keep", "--realm", "work", "--", "room"],
            "takes-each-kept-copy.sh hands the locked client each copy after these \
             words, which are the carrier's own for a room in a realm: where they \
             change here they change there"
        );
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
            shown.iter().any(|copy| copy.get(field).is_some()),
            "a copy may carry `{field}`, which no line of kept-copies.jsonl holds, so \
             the locked client is never shown it: a copy made from a record that \
             holds it joins the lines"
        );
    }
}
