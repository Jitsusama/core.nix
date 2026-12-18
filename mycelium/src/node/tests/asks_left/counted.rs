//! Skiff's node counts, outside every fence, what stands laid of
//! the scratch a carried session's carry brought, and hands that
//! count to tern, the machine the session left, with its ask that
//! the scratch left there be taken.
//!
//! Skiff holds each arrival as `landed.rs` has it, and its
//! `pi-carry` is one the test writes, which keeps the words it was
//! run with and says what a case has it say. What tern's link hears
//! is the ask as it crosses the node's socket, so a case holds what
//! a link of any build would be handed.

use super::super::asked_carry::{given, stands_in_as};
use super::super::carried::heard;
use super::landed::{
    HARBOUR, LAST, QUEST, arrival_says, asked_of, later, logged, skiff_landed_on, terns_end, whole,
};
use super::*;
use crate::carry::settle::{Settler, Settles};
use crate::node::carried::counts_laid::read;

/// The sum the stand-in says of each part it counts.
fn sum() -> String {
    "a".repeat(64)
}

/// What a stand-in runs that counts one part of the session it is
/// asked of, carried from the machine it is told.
fn counts_one() -> String {
    let part = concat!(
        r#"{"kind":"counts","file":"%s.scratch.0.tar","#,
        r#""entries":3,"bytes":4096,"sha256":"%s"}"#,
    );
    let last = concat!(
        r#"{"kind":"counted","session":"%s","from":"%s","#,
        r#""carry":"2026-11-28T20:00:12Z","parts":1}"#,
    );
    format!(
        "printf '{part}\\n' \"$4\" {}\nprintf '{last}\\n' \"$4\" \"$6\"",
        sum()
    )
}

/// What a stand-in runs that counts nothing and says why.
const COUNTS_NONE: &str = r#"echo '{"kind":"failed","why":"its done file names no part"}'
exit 1"#;

/// Skiff's node in `dir` holding the arrival of each of `sessions`
/// from tern, its `pi-carry` one that keeps the words it was run
/// with in `dir`'s `given` and then runs `counts`.
fn skiff_counting(dir: &Path, sessions: &[&str], counts: &str) -> Shared<Memory> {
    let mut node = skiff_landed_on(dir, sessions);
    let given = dir.join("given").display().to_string();
    stands_in_as(
        dir,
        &format!("#!/bin/sh\necho \"$*\" >> {given}\n{counts}\n"),
    );
    node.settles = Some(Arc::new(Settler::new(Settles {
        kept: dir.join("settles.jsonl"),
        program: dir.join("pi-carry"),
        realm: "work".to_owned(),
        answers_within: Duration::from_secs(60),
    })));
    node
}

/// The ask tern's link is handed of `session` with `arrival` where
/// skiff counted the one part [`counts_one`] says.
fn with_its_count(session: &str, arrival: &Value) -> Value {
    let counted = json!({"carry": "2026-11-28T20:00:12Z", "parts": [{
        "file": format!("{session}.scratch.0.tar"), "entries": 3, "bytes": 4096, "sha256": sum(),
    }]});
    json!({"SettleLanded": {"session": session, "arrival": arrival, "from_counted": counted}})
}

/// Answers the ask numbered `ask` that tern took nothing, and waits
/// until skiff's log says so of its ask numbered `nth`.
async fn took_none(writing: &mut tokio::net::unix::OwnedWriteHalf, ask: &Value, nth: u32) {
    let why = "tern lists what it would take, and took none";
    says(writing, &json!({"ask": ask, "reply": {"Err": why}})).await;
    logged(&format!(
        "the scratch s-harbour's carry left on tern isn't taken, at ask {nth} of 16 at the \
         most: {why}"
    ))
    .await;
}

// The arrival file is the session's word: a fenced command of its
// hypha writes it. A scratch that crossed in parts is let go on
// the machine left only on what the landing's node itself counted
// laid, so the node runs `pi-carry counts` for the hypha, session
// and machine of its own hold, in no fence, and hands what that
// says beside the file. One writing of the file is counted once,
// however often its ask is made again, and a new writing anew.
#[tokio::test]
async fn a_landing_hands_with_its_ask_what_it_counted_laid_outside_every_fence() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let node = skiff_counting(dir.path(), &[HARBOUR], &counts_one());
    let (mut lines, mut writing) = carried(&node, &terns_end()).await;
    arrival_says(dir.path(), HARBOUR, &whole(1));
    node.settle_carries();
    let first = heard(&mut lines).await;
    assert_eq!(
        first["asked"],
        with_its_count(HARBOUR, &whole(1)),
        "the ask hands what the node counted, beside the arrival file and never in it"
    );
    let counts = format!("counts {QUEST} --session {HARBOUR} --from tern");
    assert_eq!(
        given(dir.path()),
        std::slice::from_ref(&counts),
        "its pi-carry is asked to count for the hypha, session and machine of the node's hold"
    );
    took_none(&mut writing, &first["ask"], 1).await;

    // A minute on the ask is made again, with the count kept.
    later(Duration::from_secs(61)).await;
    node.settle_carries();
    let second = heard(&mut lines).await;
    assert_eq!(
        (&second["asked"], given(dir.path()).len()),
        (&with_its_count(HARBOUR, &whole(1)), 1),
        "an ask made again hands the count of that writing, which is counted once"
    );
    took_none(&mut writing, &second["ask"], 2).await;

    // The file is written anew: what stands laid may be other.
    arrival_says(dir.path(), HARBOUR, &whole(2));
    node.settle_carries();
    let third = heard(&mut lines).await;
    assert_eq!(
        (&third["asked"], given(dir.path())),
        (&with_its_count(HARBOUR, &whole(2)), vec![counts; 2]),
        "a new writing of the file is counted anew"
    );
}

// A run that counts nothing fails no ask: the ask goes as one from
// before the count does, and no count proves nothing laid. The log
// says why once a writing, and that writing is counted three times
// at the most, so a scratch that can't be counted costs its node
// three short runs and no more.
#[tokio::test]
async fn a_count_that_fails_fails_no_ask_and_is_tried_three_times_a_writing_at_the_most() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let node = skiff_counting(dir.path(), &[HARBOUR], COUNTS_NONE);
    let (mut lines, mut writing) = carried(&node, &terns_end()).await;
    arrival_says(dir.path(), HARBOUR, &whole(1));
    node.settle_carries();
    for nth in 1..=4 {
        let ask = asked_of(&mut lines, HARBOUR, &whole(1)).await;
        took_none(&mut writing, &ask, nth).await;
        later(Duration::from_secs(3601)).await;
        node.settle_carries();
    }
    assert_eq!(
        given(dir.path()).len(),
        3,
        "four asks of one writing, each with no count, and three runs that counted nothing"
    );
    assert_eq!(
        crate::lines::said_holding("isn't counted outside a fence"),
        [
            "the scratch s-harbour's carry laid here from tern isn't counted outside a fence, so \
          it is asked taken with no count, which proves nothing laid; this writing of its \
          arrival is counted 3 times at the most: it exited 1: its done file names no part"
        ],
        "the log says why once for the writing, and what the program said"
    );
}

// A machine whose sessions run as another account than its node
// runs a word in no fence only through the launcher it declares
// for one. One that declares none counts nothing: each ask goes
// with no count, its `pi-carry` is never run, and the log says so
// once in a run of the node, whatever the arrivals.
#[tokio::test]
async fn a_landing_that_declares_no_run_in_no_fence_hands_no_count_and_says_so_once() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut node = skiff_counting(dir.path(), &[HARBOUR, LAST], &counts_one());
    node.starts_apart = true;
    let (mut lines, mut writing) = carried(&node, &terns_end()).await;
    for session in [HARBOUR, LAST] {
        arrival_says(dir.path(), session, &whole(1));
    }
    node.settle_carries();
    for session in [HARBOUR, LAST] {
        let ask = asked_of(&mut lines, session, &whole(1)).await;
        let took = json!({"Ok": {"Settled": {"trees": [], "scratch_left": [], "let": 0}}});
        says(&mut writing, &json!({"ask": ask, "reply": took})).await;
    }
    let said = crate::lines::said_holding("is counted by no run outside a fence");
    assert_eq!(
        said.len(),
        1,
        "two arrivals asked with no count, and the log told once why: {said:?}"
    );
    assert!(
        said[0].starts_with("the scratch s-harbour's carry laid here from tern is counted"),
        "it names the first scratch it would have counted: {said:?}"
    );
    assert_eq!(
        given(dir.path()),
        Vec::<String>::new(),
        "and its pi-carry is run for none of them"
    );
}

// The program is another's, so the node holds what it says to a
// shape before it hands any of it: a line for each part, then one
// last line that says the count is whole, of this session from
// this machine and of as many parts as were said. Anything else
// counts nothing, and says why in words for the log.
#[test]
fn what_the_program_says_is_a_count_only_where_it_ends_whole_and_of_what_was_asked() {
    let part = |nth: u32| {
        json!({"kind": "counts", "file": format!("s-harbour.scratch.{nth}.tar"),
               "entries": nth, "bytes": 4096, "sha256": sum()})
    };
    let last = |session: &str, from: &str, parts: u32| {
        json!({"kind": "counted", "session": session, "from": from,
               "carry": "2026-11-28T20:00:12Z", "parts": parts})
    };
    let said = |lines: &[Value]| {
        let lines: Vec<String> = lines.iter().map(|line| format!("{line}\n")).collect();
        lines.concat().into_bytes()
    };
    let counted = |code: i32, lines: &[Value]| read(code, &said(lines), "s-harbour", "tern");
    let whole = [
        part(0),
        json!({"kind": "from-later", "file": "x"}),
        part(1),
        last("s-harbour", "tern", 2),
    ];
    let read_whole = counted(0, &whole).expect("a count that ends whole reads");
    assert_eq!(
        serde_json::to_value(&read_whole).expect("a count is JSON"),
        json!({"carry": "2026-11-28T20:00:12Z", "parts": [
            {"file": "s-harbour.scratch.0.tar", "entries": 0, "bytes": 4096, "sha256": sum()},
            {"file": "s-harbour.scratch.1.tar", "entries": 1, "bytes": 4096, "sha256": sum()},
        ]}),
        "each part in the order it was said, a line of a kind from later passed over"
    );
    let mut unsummed = part(0);
    unsummed["sha256"] = json!("whole");
    let mut no_bytes = part(0);
    no_bytes.as_object_mut().expect("a line").remove("bytes");
    let mut no_carry = last("s-harbour", "tern", 1);
    no_carry.as_object_mut().expect("a line").remove("carry");
    let failed = json!({"kind": "failed", "why": "its done file names no part"});
    for (what, code, lines, says) in [
        (
            "one that failed",
            1,
            vec![failed],
            "it exited 1: its done file names no part",
        ),
        (
            "one that exited otherwise and said a count",
            64,
            whole.to_vec(),
            "it exited 64",
        ),
        (
            "no last line",
            0,
            vec![part(0)],
            "no line that says its count is whole",
        ),
        (
            "a last line of another session",
            0,
            vec![part(0), last("s-zulu", "tern", 1)],
            "another session or machine",
        ),
        (
            "a last line of another machine",
            0,
            vec![part(0), last("s-harbour", "heron", 1)],
            "another session or machine",
        ),
        (
            "a last line that counts more parts than were said",
            0,
            vec![part(0), last("s-harbour", "tern", 2)],
            "other than the parts it said",
        ),
        (
            "a last line that names no carry",
            0,
            vec![part(0), no_carry],
            "names no carry",
        ),
        (
            "a line after the last",
            0,
            vec![part(0), last("s-harbour", "tern", 1), part(1)],
            "a line after the one that ends its count",
        ),
        (
            "a part with no bytes",
            0,
            vec![no_bytes, last("s-harbour", "tern", 1)],
            "a part with no file, entries, bytes or sum",
        ),
        (
            "a part whose sum is none",
            0,
            vec![unsummed, last("s-harbour", "tern", 1)],
            "past a bound: a part's sum is no SHA-256",
        ),
        (
            "no part at all",
            0,
            vec![last("s-harbour", "tern", 0)],
            "past a bound: it names no part",
        ),
    ] {
        let read = counted(code, &lines);
        assert!(
            read.as_ref().is_err_and(|why| why.contains(says)),
            "{what}: wanted nothing counted and a why holding {says:?}, and it read as {read:?}"
        );
    }
    let unread = read(0, b"counted\n", "s-harbour", "tern");
    assert!(
        unread
            .as_ref()
            .is_err_and(|why| why.contains("a line that is no object")),
        "a line that is no JSON counts nothing: {unread:?}"
    );
}
