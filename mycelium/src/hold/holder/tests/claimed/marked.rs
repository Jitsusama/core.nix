//! The mark of a claim as its node lays, reads and takes it away, and
//! what a node reads of a hold's record before and after it lays one:
//! whether its holder goes by a mark at all, and whether it has
//! answered. The node's side is built on these calls alone, so each
//! is held here to the files it leaves and reads.

use std::fs;
use std::path::Path;

use serde_json::{Value, json};

use crate::hold::holder::claimed::{self, Answer, Claim};

/// The id the hold of these cases is held as.
const ID: &str = "marked1";

/// Writes `said` as the record of the hold in `dir`.
fn records(dir: &Path, said: &Value) {
    fs::write(dir.join(format!("{ID}.json")), said.to_string()).expect("the record is written");
}

/// A record a holder writes of a hold, `parked` or not, with `more`
/// said beside what every record says.
fn record(parked: bool, more: &Value) -> Value {
    let mut said = json!({
        "id": ID, "command": ["sh"], "folder": "/", "holder": 1, "pid": u32::from(!parked),
        "parked": parked, "since": "2026-12-18T00:00:00Z",
    });
    let (Value::Object(said_so), Value::Object(more)) = (&mut said, more) else {
        panic!("a record and what it says beside are objects");
    };
    said_so.extend(more.clone());
    said
}

#[test]
fn a_mark_laid_says_its_claim_whole_and_goes_when_lifted() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let claim = Claim::of_this_process("c-1", "run-1").expect("a claim of this process");
    assert!(
        !claimed::stands(dir.path(), ID) && claimed::laid(dir.path(), ID).is_none(),
        "no mark stands before one is laid"
    );

    claimed::lay(dir.path(), ID, &claim).expect("the mark is laid");

    let mark = claimed::mark(dir.path(), ID);
    assert_eq!(
        mark,
        dir.path().join("marked1.claimed"),
        "the mark lies beside the record, named for its hold"
    );
    let said: Value =
        serde_json::from_slice(&fs::read(&mark).expect("the mark is read")).expect("it is JSON");
    let at = said["at"].as_str();
    let at = at.expect("the mark says when its claim was made");
    assert_eq!(
        said,
        json!({
            "carry": "c-1", "run": "run-1", "pid": std::process::id(),
            "pid_started": claim.pid_started, "at": at,
        }),
        "the mark names the carry, its run, its claimer with when it started, and when \
         the claim was made"
    );
    assert!(claimed::stands(dir.path(), ID), "the mark stands");
    assert_eq!(
        claimed::laid(dir.path(), ID),
        Some(claim.clone()),
        "the mark reads as the claim laid"
    );
    assert!(claim.lives(), "its claimer, this process, runs");
    let left: Vec<_> = fs::read_dir(dir.path())
        .expect("the folder is read")
        .filter_map(|entry| Some(entry.ok()?.file_name()))
        .collect();
    assert_eq!(
        left,
        ["marked1.claimed"],
        "nothing staged is left beside it"
    );

    assert!(
        claimed::lift(dir.path(), ID).expect("the mark is taken away"),
        "a mark stood to take away"
    );
    assert!(!claimed::stands(dir.path(), ID), "no mark stands after");
    assert!(
        !claimed::lift(dir.path(), ID).expect("nothing is no failure"),
        "none stood the second time"
    );
}

// A mark laid by a node that said no time of its claim names none,
// and reads as the claim it says all the same.
#[test]
fn a_mark_that_says_no_time_reads_as_its_claim_and_says_none() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let claim = Claim::of_this_process("c-1", "run-1").expect("a claim of this process");
    let named = json!({
        "carry": "c-1", "run": "run-1", "pid": claim.pid, "pid_started": claim.pid_started,
    });
    fs::write(claimed::mark(dir.path(), ID), named.to_string()).expect("the mark is written");

    let laid = claimed::laid(dir.path(), ID).expect("the mark reads as a claim");

    assert_eq!(
        (
            laid.carry.as_str(),
            laid.run.as_str(),
            laid.pid,
            laid.pid_started
        ),
        ("c-1", "run-1", claim.pid, claim.pid_started),
        "the claim is the one the mark names"
    );
    let said = serde_json::to_value(&laid).expect("a claim is JSON");
    assert!(
        said["at"].is_null(),
        "wanted: no time said of a mark that names none: {said}"
    );
}

// The time a claim says is its node's own, read as the claim is
// made. The program that settles a carry takes away only a park
// made at or before it, so a time from anywhere else could keep a
// marker that should go, or take one that should stay.
#[test]
fn a_claim_says_when_it_was_made_by_the_clock_of_the_process_that_makes_it() {
    let before = jiff::Timestamp::now();
    let claim = Claim::of_this_process("c-1", "run-1").expect("a claim of this process");
    let after = jiff::Timestamp::now();

    let said = serde_json::to_value(&claim).expect("a claim is JSON");
    let at: Option<jiff::Timestamp> = said["at"].as_str().and_then(|at| at.parse().ok());
    assert!(
        at.is_some_and(|at| before <= at && at <= after),
        "wanted: a time from {before} to {after}, as RFC 3339 says one; the claim says {said}"
    );
}

// A mark is never unread for its time: what it says of when its
// claim was made is given back as it stands where it is a string,
// a time or not, and as none where it is anything else, and the
// claim is read all the same.
#[test]
fn a_mark_gives_back_the_time_it_says_and_is_never_unread_for_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let claim = Claim::of_this_process("c-1", "run-1").expect("a claim of this process");
    for (at, given) in [
        (json!("2026-12-18T15:59:58.123456789Z"), true),
        (json!("yesterday at four"), true),
        (json!(1_797_609_598), false),
        (json!({"seconds": 5}), false),
        (Value::Null, false),
    ] {
        let named = json!({
            "carry": "c-1", "run": "run-1", "pid": claim.pid, "pid_started": claim.pid_started,
            "at": at,
        });
        fs::write(claimed::mark(dir.path(), ID), named.to_string()).expect("the mark is written");

        let laid = claimed::laid(dir.path(), ID);

        let said = serde_json::to_value(&laid).expect("a claim is JSON");
        let wanted = if given { at.clone() } else { Value::Null };
        assert_eq!(
            (&said["run"], &said["at"]),
            (&json!("run-1"), &wanted),
            "wanted: a mark whose `at` is {at} to read as its claim, saying {wanted} of when"
        );
    }
}

#[test]
fn a_claim_lives_only_while_the_process_it_names_started_when_it_says() {
    let claim = Claim::of_this_process("c-1", "run-1").expect("a claim of this process");
    let another = Claim {
        pid_started: claim.pid_started + 1,
        ..claim.clone()
    };
    let mut ran = std::process::Command::new("true")
        .spawn()
        .expect("it starts");
    let gone = Claim {
        pid: ran.id(),
        ..claim.clone()
    };
    ran.wait().expect("it ends");

    assert!(claim.lives(), "this process runs, started when it says");
    assert!(
        !another.lives(),
        "a process started at another time took the claimer's number"
    );
    assert!(!gone.lives(), "a process that ended claims nothing");
}

#[test]
fn a_mark_that_cant_be_read_stands_and_says_no_claim() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mark = claimed::mark(dir.path(), ID);
    let long = format!(r#"{{"carry": "{}"}}"#, "c".repeat(8192));
    for unread in [&b"{\"carry\": \"c-1\", \"ru"[..], long.as_bytes()] {
        fs::write(&mark, unread).expect("the mark is written");
        assert!(
            claimed::stands(dir.path(), ID) && claimed::laid(dir.path(), ID).is_none(),
            "a mark of {} bytes that names no claim stands all the same",
            unread.len()
        );
    }
    fs::remove_file(&mark).expect("the mark goes");
    std::os::unix::fs::symlink(dir.path().join("elsewhere"), &mark).expect("a link is laid");
    assert!(
        claimed::stands(dir.path(), ID) && claimed::laid(dir.path(), ID).is_none(),
        "a link where the mark goes stands, and nothing is read through it"
    );
}

#[test]
fn only_a_record_that_says_so_is_of_a_holder_that_goes_by_a_claim() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    assert!(
        !claimed::honoured(dir.path(), ID),
        "no record says nothing of its holder"
    );
    for (more, honoured) in [
        (json!({}), false),
        (json!({"viewers_say": []}), false),
        (json!({"honours": []}), false),
        (json!({"honours": ["another"]}), false),
        (json!({"honours": ["another", "claimed"]}), true),
        (json!({"honours": ["claimed"], "boot": "b-1"}), true),
    ] {
        records(dir.path(), &record(true, &more));
        assert_eq!(
            claimed::honoured(dir.path(), ID),
            honoured,
            "a record that says {more} beside what it holds"
        );
    }
    fs::write(
        dir.path().join(format!("{ID}.json")),
        b"{\"honours\": [\"claimed\"]}",
    )
    .expect("the record is written");
    assert!(
        !claimed::honoured(dir.path(), ID),
        "what says so and is no holder's record is not taken"
    );
}

#[test]
fn a_record_answers_a_claim_only_while_it_says_parked_and_the_run() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    assert_eq!(
        claimed::answered(dir.path(), ID),
        Answer::Never,
        "no record answers nothing"
    );
    for (parked, more, answer) in [
        (true, json!({"honours": ["claimed"]}), Answer::Waits),
        (
            true,
            json!({"honours": ["claimed"], "claimed": "run-1"}),
            Answer::Run("run-1".to_owned()),
        ),
        (false, json!({"honours": ["claimed"]}), Answer::Never),
        // A holder writes no such record: one that runs answers none.
        (false, json!({"claimed": "run-1"}), Answer::Never),
    ] {
        records(dir.path(), &record(parked, &more));
        assert_eq!(
            claimed::answered(dir.path(), ID),
            answer,
            "a record that says parked {parked} and {more}"
        );
    }
    fs::write(
        dir.path().join(format!("{ID}.json")),
        b"{\"claimed\": \"run",
    )
    .expect("the record is written");
    assert_eq!(
        claimed::answered(dir.path(), ID),
        Answer::Never,
        "a record that can't be read answers nothing"
    );
}
