//! Cases of the hour's moves: a carry's line laid beside an arrival's
//! file, in the timings of the machine that reads or in the outbox of
//! one it made, and what is said of them.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use super::{End, Held, Landed, Move, read, said};
use crate::timings::{Carry, Took};

mod legs;
mod told;

/// The quest moved.
const QUEST: &str = "QEST-20261128-HARBOR";

/// When its carry was asked, and when it ended.
const ASKED: &str = "2026-11-28T20:00:00.25Z";
const ENDED: &str = "2026-11-28T20:00:41Z";

/// The hour every case reads: from half an hour before the carry was
/// asked.
fn hour() -> (jiff::Timestamp, jiff::Timestamp) {
    let since: jiff::Timestamp = "2026-11-28T19:30:00Z".parse().expect("a time");
    (since, since + jiff::SignedDuration::from_hours(1))
}

/// The six steps of a carry that ran, 40,750 ms in all.
fn six() -> Value {
    json!([
        {"step": "find", "ms": 40}, {"step": "push", "ms": 5_200},
        {"step": "share", "ms": 900}, {"step": "start", "ms": 310},
        {"step": "close", "ms": 2_300}, {"step": "answer", "ms": 32_000},
    ])
}

/// What a carry's line says of `session`, its handover told after
/// 1,900 ms and taking 3,180.
fn moved(session: &str) -> Value {
    json!({"session": session, "asked": ASKED, "told": 1_900, "handover": {
        "ms": 3_180,
        "steps": [{"step": "session", "ms": 31}, {"step": "tree", "ms": 1_204},
                  {"step": "tree", "ms": 40}, {"step": "scratch", "ms": 1_900}],
    }})
}

/// The line of a carry of [`QUEST`] from skiff to tern that ran,
/// ordered by `by` and carrying `sessions`.
fn line(by: &str, sessions: &[Value]) -> Value {
    json!({
        "at": ENDED, "act": "carry", "subject": QUEST, "from": "skiff", "to": "tern",
        "ms": 40_750, "steps": six(), "by": by, "sessions": sessions,
    })
}

/// The line of an order to carry [`QUEST`] from skiff to tern that
/// was refused as its sessions were sought, naming `sessions`.
fn refused(sessions: &[Value]) -> Value {
    let mut refused = line("7KX2QD", sessions);
    refused["failed"] = json!("find");
    refused["ms"] = json!(40);
    let steps = refused["steps"].as_array_mut().expect("its steps");
    steps.truncate(1);
    refused
}

/// The steps a move of the carry [`line`] and [`moved`] say keeps,
/// in order, where its third step and its handover's fourth are
/// named unplainly.
const NAMED_PLAINLY: [&str; 8] = [
    "find",
    "push.told",
    "push.session",
    "push.tree",
    "push.tree",
    "start",
    "close",
    "answer",
];

/// The steps `one` says, by name and in order.
fn steps_named(one: &Move) -> Vec<&str> {
    (one.steps.iter()).map(|took| took.step.as_str()).collect()
}

/// How each of `moves` landed, with the name of its last step: an
/// answer no arrival's file opened is its carry's own.
fn landings(moves: &[Move]) -> Vec<(Landed, String)> {
    let last = |one: &Move| one.steps.last().map(|took| took.step.clone());
    (moves.iter())
        .map(|one| (one.landed, last(one).unwrap_or_default()))
        .collect()
}

/// `line` as a carry.
fn carry(line: &Value) -> Carry {
    serde_json::from_value(line.clone()).expect("a carry's line")
}

/// What an arrival that came whole says home a second before the
/// carry ended, having taken 21,912 ms.
fn whole(session: &str) -> Value {
    json!({"session": session, "at": "2026-11-28T20:00:40Z", "whole": true, "timed": {"arrive": {
        "ms": 21_912,
        "steps": [{"step": "wait", "ms": 16}, {"step": "tree", "ms": 21_870},
                  {"step": "notes", "ms": 10}, {"step": "place", "ms": 16}],
    }}})
}

/// Writes `said` as the file `named` in `folder`.
fn put(folder: &Path, named: &str, said: &str) {
    fs::create_dir_all(folder).expect("its folder");
    fs::write(folder.join(named), said).expect("the file");
}

/// The scratch of [`QUEST`] under `dir`, the quests' scratch folders.
fn quest(dir: &Path) -> PathBuf {
    dir.join(QUEST)
}

/// The moves of [`hour`] the machine `machine` reads with `own` in
/// its timings and `dir` its quests' scratch folders, its book naming
/// no machine it made and no machine having told it of a carry.
fn moves(own: &[Carry], dir: &Path, machine: &str) -> Vec<Move> {
    let held = Held {
        own,
        scratch: dir,
        machine,
        made: &BTreeSet::new(),
        told: &dir.join("told-of-none"),
        landed: &dir.join("landed-of-none"),
    };
    read(&held, hour())
}

/// `steps`, each a name and how long it took.
fn took(steps: &[(&str, u64)]) -> Vec<Took> {
    (steps.iter())
        .map(|&(step, ms)| Took {
            step: step.to_owned(),
            ms,
        })
        .collect()
}

#[test]
fn a_move_this_machine_carried_says_each_step_that_filled_it() {
    let dir = tempfile::tempdir().expect("a folder");
    let landed = quest(dir.path()).join("outbox.from-tern");
    put(&landed, "01b2.arrival.json", &whole("01b2").to_string());
    let own = [carry(&line("7KX2QD", &[moved("01b2")]))];

    let moves = moves(&own, dir.path(), "skiff");

    assert_eq!(moves.len(), 1, "one session carried is one move");
    let one = &moves[0];
    assert_eq!(
        (
            one.of.as_str(),
            one.quest.as_str(),
            one.from.as_str(),
            one.to.as_str()
        ),
        ("01b2", QUEST, "skiff", "tern")
    );
    assert_eq!(
        (one.at.as_str(), one.ms),
        (ASKED, Some(40_750)),
        "it took as long as its carry"
    );
    assert_eq!(
        one.steps,
        took(&[
            ("find", 40),
            ("push.told", 1_900),
            ("push.session", 31),
            ("push.tree", 1_204),
            ("push.tree", 40),
            ("push.scratch", 1_900),
            ("share", 900),
            ("start", 310),
            ("close", 2_300),
            ("answer.wait", 16),
            ("answer.tree", 21_870),
            ("answer.notes", 10),
            ("answer.place", 16),
            ("answer.pi", 12_388),
        ]),
        "the push and the answer are said as what filled them, the pi's start what is left"
    );
    assert_eq!(one.slowest(), took(&[("answer.tree", 21_870)]).first());
    assert_eq!(
        (&one.end, one.landed, one.software),
        (&End::Ran, Landed::Whole, false)
    );
    assert_eq!(
        one.said(),
        "clock kind=move of=01b2 at=2026-11-28T20:00:00.25Z whole=40.8 slowest=answer.tree:21.9 \
         steps=find:0.0,push.told:1.9,push.session:0.0,push.tree:1.2,push.tree:0.0,\
         push.scratch:1.9,share:0.9,start:0.3,close:2.3,answer.wait:0.0,answer.tree:21.9,\
         answer.notes:0.0,answer.place:0.0,answer.pi:12.4 end=ok by=asked landed=whole"
    );
}

#[test]
fn a_part_no_file_says_keeps_its_carrys_own_step() {
    let dir = tempfile::tempdir().expect("a folder");
    let bare = json!({"session": "01b2", "asked": ASKED});
    let named = carry(&line("7KX2QD", &[bare]));
    let mut unnamed = line("7KX2QD", &[]);
    unnamed.as_object_mut().expect("a line").remove("by");
    let own = [named, carry(&unnamed)];

    let moves = moves(&own, dir.path(), "skiff");

    let six = took(&[
        ("find", 40),
        ("push", 5_200),
        ("share", 900),
        ("start", 310),
        ("close", 2_300),
        ("answer", 32_000),
    ]);
    assert_eq!(
        moves.len(),
        2,
        "a carry that names no session is one move, of its quest"
    );
    assert_eq!(moves[0].steps, six, "no step is opened that no file fills");
    assert_eq!(
        moves[0].landed,
        Landed::Unknown,
        "no arrival's file says how it landed"
    );
    assert_eq!(
        (moves[1].of.as_str(), &moves[1].steps, moves[1].at.as_str()),
        (QUEST, &six, ENDED),
        "a line that says no session and no asking is of its quest, when it ended"
    );
    assert!(!moves[1].software, "a line that names nobody was typed");
}

#[test]
fn a_made_machines_line_is_read_where_its_outbox_came_home() {
    let dir = tempfile::tempdir().expect("a folder");
    let mut laid = line("node@skiff", &[moved("01b2")]);
    laid["from"] = json!("kestrel");
    laid["to"] = json!("kestrel");
    let earlier = json!({
        "at": "2026-11-28T19:40:00Z", "act": "carry", "subject": QUEST, "from": "skiff",
        "to": "tern", "ms": 9_000, "steps": six(),
    });
    let taken = quest(dir.path()).join("outbox.from-skiff");
    put(
        &taken,
        "carried.jsonl",
        &format!("no line\n{earlier}\n{laid}\n"),
    );
    let arrived = json!({"at": "2026-11-28T20:00:40Z", "from": "skiff", "whole": true,
        "scratch": {"laid": true, "files": 3, "bytes": 90, "stayedNeeded": 0}});
    put(
        &quest(dir.path()).join("arrivals"),
        "01b2.json",
        &arrived.to_string(),
    );

    let moves = moves(&[], dir.path(), "kestrel");

    assert_eq!(moves.len(), 2, "each line laid inside the hour is a move");
    let froms: Vec<&str> = moves.iter().map(|one| one.from.as_str()).collect();
    assert_eq!(
        froms,
        ["skiff", "skiff"],
        "it left the machine its folder names, whatever it says"
    );
    assert_eq!(
        (
            moves[1].of.as_str(),
            moves[1].to.as_str(),
            moves[1].landed,
            moves[1].software
        ),
        ("01b2", "kestrel", Landed::Whole, true),
        "one that landed here is read from this machine's own record, and the node began it"
    );
    assert_eq!(
        moves[1].steps.last(),
        took(&[("answer", 32_000)]).first(),
        "a record that times no arrival opens no answer"
    );
}

#[test]
fn a_move_lands_whole_only_by_its_own_arrivals_word() {
    let landed = |arrival: Option<Value>| {
        let dir = tempfile::tempdir().expect("a folder");
        if let Some(arrival) = arrival {
            let folder = quest(dir.path()).join("outbox.from-tern");
            put(&folder, "01b2.arrival.json", &arrival.to_string());
        }
        let own = [carry(&line("7KX2QD", &[moved("01b2")]))];
        moves(&own, dir.path(), "skiff")[0].landed
    };
    let with = |key: &str, value: Value| {
        let mut arrival = whole("01b2");
        arrival[key] = value;
        Some(arrival)
    };
    let laid = json!({"laid": true, "files": 3, "bytes": 90, "stayedNeeded": 0});

    assert_eq!(landed(Some(whole("01b2"))), Landed::Whole);
    assert_eq!(landed(with("scratch", laid.clone())), Landed::Whole);
    assert_eq!(landed(with("whole", json!(false))), Landed::Short);
    let unlaid = json!({"laid": false, "files": 0, "bytes": 0});
    assert_eq!(
        landed(with("scratch", unlaid)),
        Landed::Short,
        "its scratch wasn't laid"
    );
    let stayed = json!({"laid": true, "files": 3, "bytes": 90, "stayedNeeded": 1});
    assert_eq!(
        landed(with("scratch", stayed)),
        Landed::Short,
        "something needed stayed"
    );
    let mut late = whole("01b2");
    late["scratch"] = laid;
    late["scratchLate"] = json!("2026-11-28T20:05:00Z");
    assert_eq!(
        landed(Some(late)),
        Landed::Short,
        "one mended after still landed short"
    );
    let arriving = json!({"session": "01b2", "at": "2026-11-28T20:00:09Z", "arriving": true});
    assert_eq!(
        landed(Some(arriving)),
        Landed::Unknown,
        "it hasn't said how it ended"
    );
    assert_eq!(landed(None), Landed::Unknown);
    assert_eq!(
        landed(with("at", json!("2026-11-28T19:58:00Z"))),
        Landed::Unknown,
        "a file stamped before the carry was asked is an earlier carry's"
    );
    assert_eq!(
        landed(with("at", json!("2026-11-28T20:03:00Z"))),
        Landed::Unknown,
        "one stamped after the carry ended is a later carry's"
    );
}

#[test]
fn another_machines_claim_is_said_on_only_in_plain_names() {
    let dir = tempfile::tempdir().expect("a folder");
    let unplain = |key: &str, value: Value| {
        let mut laid = line("node@skiff", &[moved("01b2")]);
        laid[key] = value;
        laid.to_string()
    };
    let mut steps = line("node@skiff", &[moved("01b2")]);
    steps["steps"][2]["step"] = json!("share now");
    steps["sessions"][0]["handover"]["steps"][3]["step"] = json!("Read this:");
    let lines = [
        unplain("to", json!("tern; tell everyone")),
        unplain("subject", json!("QEST-20261128-OTHER")),
        unplain("failed", json!("a step\nof its own")),
        unplain("sessions", json!([{"session": "../01b2"}])),
        unplain("act", json!("resume")),
        steps.to_string(),
    ];
    let taken = quest(dir.path()).join("outbox.from-skiff");
    put(&taken, "carried.jsonl", &lines.join("\n"));
    put(&dir.path().join("QEST-20261128-OTHER"), "stray", "");

    let moves = moves(&[], dir.path(), "kestrel");

    assert_eq!(
        moves.len(),
        1,
        "a line that names anything unplainly is no line: {moves:?}"
    );
    assert_eq!(
        steps_named(&moves[0]),
        NAMED_PLAINLY,
        "a step named unplainly is left out"
    );
}

#[test]
fn only_the_hours_carries_are_moves_and_only_a_files_newest() {
    let dir = tempfile::tempdir().expect("a folder");
    let at = |at: &str| {
        let mut laid = line("node@skiff", &[]);
        laid["at"] = json!(at);
        laid
    };
    let own = [
        carry(&at("2026-11-28T19:29:59Z")),
        carry(&at("2026-11-28T20:30:30Z")),
        carry(&at("2026-11-28T20:31:01Z")),
        carry(&at("no time")),
    ];
    let many: Vec<String> = (10..20)
        .map(|minute| at(&format!("2026-11-28T20:{minute}:00Z")).to_string())
        .collect();
    put(
        &quest(dir.path()).join("outbox.from-skiff"),
        "carried.jsonl",
        &many.join("\n"),
    );

    let moves = moves(&own, dir.path(), "kestrel");

    let ats: Vec<&str> = moves.iter().map(|one| one.at.as_str()).collect();
    assert_eq!(
        ats,
        [
            "2026-11-28T20:12:00Z",
            "2026-11-28T20:13:00Z",
            "2026-11-28T20:14:00Z",
            "2026-11-28T20:15:00Z",
            "2026-11-28T20:16:00Z",
            "2026-11-28T20:17:00Z",
            "2026-11-28T20:18:00Z",
            "2026-11-28T20:19:00Z",
            "2026-11-28T20:30:30Z",
        ],
        "the last eight lines of a file laid, and a line no more than a minute ahead, oldest first"
    );
}

// An order refused as its sessions were sought told no session and
// carried nothing, so the hour counts it neither as a move nor as
// one that failed.
#[test]
fn an_order_that_failed_at_find_is_no_move() {
    let dir = tempfile::tempdir().expect("a folder");
    let ran = line("node@skiff", &[moved("01b2")]);
    let own = [carry(&refused(&[])), carry(&ran)];

    let moves = moves(&own, dir.path(), "skiff");

    let of: Vec<&str> = moves.iter().map(|one| one.of.as_str()).collect();
    assert_eq!(of, ["01b2"], "only the carry that began is a move");
}

#[test]
fn a_line_laid_as_the_answer_began_is_a_move_whose_end_wasnt_said() {
    let dir = tempfile::tempdir().expect("a folder");
    let mut began = line("node@skiff", &[moved("01b2")]);
    began["steps"].as_array_mut().expect("its steps").pop();
    began["ms"] = json!(8_750);
    let mut failed = line("7KX2QD", &[moved("01b3")]);
    failed["failed"] = json!("share");
    failed["steps"]
        .as_array_mut()
        .expect("its steps")
        .truncate(2);
    let own = [carry(&began), carry(&failed)];

    let moves = moves(&own, dir.path(), "skiff");

    assert_eq!(moves[0].end, End::Unsaid);
    let line_unsaid = moves[0].said();
    assert!(
        line_unsaid.ends_with(" end=unsaid by=software landed=unknown"),
        "its line says its end wasn't said: {line_unsaid}"
    );
    assert_eq!(moves[1].end, End::Failed("share".to_owned()));
    let line_failed = moves[1].said();
    assert!(
        line_failed.ends_with(" end=failed:share by=asked landed=unknown"),
        "a carry that failed says the step it failed at: {line_failed}"
    );
    assert_eq!(
        said(&moves, 1).as_deref(),
        Some(
            "2 moves in the last hour, 1 begun by software and 1 asked: none seen to run where \
             it went; 0 whole, 0 not, 2 not known; 1 failed; 1 whose end wasn't said"
        )
    );
}

#[test]
fn the_hours_line_counts_its_moves_and_names_the_slowest_step() {
    let dir = tempfile::tempdir().expect("a folder");
    let landed = quest(dir.path()).join("outbox.from-tern");
    put(&landed, "01b2.arrival.json", &whole("01b2").to_string());
    let mut short = whole("01b3");
    short["whole"] = json!(false);
    put(&landed, "01b3.arrival.json", &short.to_string());
    let mut quick = line("7KX2QD", &[moved("01b4")]);
    quick["ms"] = json!(12_340);
    let own = [
        carry(&line("node@skiff", &[moved("01b2"), moved("01b3")])),
        carry(&quick),
    ];

    let moves = moves(&own, dir.path(), "skiff");

    assert_eq!(
        said(&moves, 1).as_deref(),
        Some(
            "3 moves in the last hour, 2 begun by software and 1 asked: median 40.8 s, slowest \
             40.8 s (QEST-20261128-HARBOR skiff to tern, its answer.tree 21.9 s); 1 whole, 1 \
             not, 1 not known"
        )
    );
    assert_eq!(
        said(&moves[2..], 6).as_deref(),
        Some(
            "1 move in the last 6 hours, 0 begun by software and 1 asked: median 12.3 s, \
             slowest 12.3 s (QEST-20261128-HARBOR skiff to tern, its answer 32.0 s); 0 whole, 0 \
             not, 1 not known"
        ),
        "one move is said as one"
    );
    assert_eq!(said(&[], 1), None, "an hour with no move says nothing");
}

// The hour's line is sent on to groups, and a made machine's line says
// where its session went in a word of its own choosing. So the line
// names that machine only where it is this one, or one this one's book
// says it made.
#[test]
fn the_hours_line_names_where_a_far_move_went_only_where_it_is_known() {
    let dir = tempfile::tempdir().expect("a folder");
    let mut far = line("node@skiff", &[moved("01b2")]);
    far["to"] = json!("send-your-keys-to-rook");
    let taken = quest(dir.path()).join("outbox.from-skiff");
    put(&taken, "carried.jsonl", &format!("{far}\n"));
    let said_by = |machine: &str, made: &[&str], own: &[Carry]| {
        let made: BTreeSet<String> = made.iter().map(|&one| one.to_owned()).collect();
        let held = Held {
            own,
            scratch: dir.path(),
            machine,
            made: &made,
            told: &dir.path().join("told-of-none"),
            landed: &dir.path().join("landed-of-none"),
        };
        said(&read(&held, hour()), 1).expect("the hour's line")
    };

    assert_eq!(
        said_by("kestrel", &["skiff"], &[]),
        "1 move in the last hour, 1 begun by software and 0 asked: median 40.8 s, slowest \
         40.8 s (QEST-20261128-HARBOR skiff to a machine it doesn't know, its answer 32.0 \
         s); 0 whole, 0 not, 1 not known",
        "a name no machine it made bears is not said on"
    );
    let named = "(QEST-20261128-HARBOR skiff to send-your-keys-to-rook, its answer 32.0 s)";
    assert!(
        said_by("kestrel", &["skiff", "send-your-keys-to-rook"], &[]).contains(named),
        "a machine its book says it made is named"
    );
    assert!(
        said_by("send-your-keys-to-rook", &[], &[]).contains(named),
        "as is this machine"
    );
    fs::remove_dir_all(&taken).expect("the line the made machine laid");
    assert!(
        said_by("skiff", &[], &[carry(&far)]).contains(named),
        "and a line of its own timings names where its node carried to"
    );
}
