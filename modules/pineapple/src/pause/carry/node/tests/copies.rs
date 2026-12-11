//! The copies a node is handed, as each maker of a stop's record
//! gives them, held to the file the mycelium core locks is shown
//! (`pineapple-hands-a-node-copies-its-client-takes` in checks.nix).
//! A node's client refuses a record with a field it doesn't keep, and
//! pineapple's tests ask a stand-in, so a record that gained a field
//! a copy carries would be refused by every room with every case
//! here green. The two halves meet at the file: this case fails
//! where a maker's copy is no line of it, and the check fails where
//! the locked client takes a line of it as no record.

use std::fs;

use serde_json::{Value, json};

use super::super::{Act, Reached, WORDS_MOST, asked};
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

#[test]
fn each_copy_a_node_is_handed_is_a_line_of_what_the_locked_client_is_shown() {
    let stops = std::env::temp_dir()
        .join(format!("pineapple-kept-copies-{}", std::process::id()))
        .join("stops");
    let _ = fs::remove_dir_all(&stops);
    fs::create_dir_all(&stops).expect("a scratch folder is made");
    let room = Reached {
        machine: "room".to_owned(),
        realm: None,
        asked: true,
    };
    let name = |record: &Value| record::file_name(record["id"].as_str().expect("an id"));
    let handed = |act: Act<'_>, name: &str| asked(act, name, &room, SENT).pop();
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
    let narrow = heard(
        "slack:C1:3.0",
        vec![
            Target::Pr {
                repo: Some("owner/name".to_owned()),
                number: 12,
            },
            Target::Realm("work".to_owned()),
            Target::Quest("QEST-1".to_owned()),
        ],
        true,
    );
    let mut long = pressed.clone();
    long["words"] = json!("w".repeat(WORDS_MOST + 1));
    let made = [
        kept(&pressed),
        kept(&resumed(&pressed, "all")),
        kept(&said),
        kept(&resumed(&said, "slack:C1:2.0")),
        kept(&narrow),
        kept(&long),
        handed(Act::End("here", RESUMED), &name(&pressed)),
    ];
    let made: String = made
        .into_iter()
        .map(|copy| copy.expect("a copy is the act's last word") + "\n")
        .collect();
    let _ = fs::remove_dir_all(stops.parent().expect("the scratch folder"));

    assert_eq!(
        made, COPIES,
        "kept-copies.jsonl holds, a line each, the copy of a stop pressed here, that \
         resumed, a stop heard and that resumed, one in shadow reaching less than \
         everything, one whose words are cut, and the bare copy of a stop kept here \
         no longer: a maker whose copy changed has its line changed with it, so the \
         locked client is shown what a node is handed"
    );
}
