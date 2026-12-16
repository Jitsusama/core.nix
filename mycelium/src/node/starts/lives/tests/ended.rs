//! How the hold a start began ended, kept on the hold's newest start.

use std::os::unix::process::ExitStatusExt as _;
use std::process::ExitStatus;
use std::time::Duration;

use serde_json::{Value, json};

use super::bounded::landed;
use super::names::present;
use super::*;
use crate::hold::outcome::Outcome;
use crate::node::starts::Ended;

/// The hold these tests end, and one beside it on its machine.
pub(super) const LEFT: (&str, &str) = ("tern", "h-left");
pub(super) const BESIDE: (&str, &str) = ("tern", "h-beside");

/// Tells `starts` that `hold` ended `after_ms` after its holder held
/// it, its program leaving with the code `exit`, as the node tells
/// the book of each hold it began that ended. The one place these
/// tests say it.
fn ends(starts: &Starts, hold: (&str, &str), after_ms: u64, exit: i32) {
    let ended = Ended {
        after_ms,
        exit: Some(exit),
        signal: None,
    };
    starts.ended(hold.0, hold.1, ended);
}

/// How a hold ended `after` its holder held it, as the book reads it
/// of the outcome its holder `kept` and of how the holder itself
/// ended, `status`, and as a line says it.
fn read(kept: Option<&Outcome>, status: Option<ExitStatus>, after: Duration) -> Value {
    serde_json::to_value(Ended::read(kept, status, after)).expect("an end")
}

/// What each start of `hold` that `starts` holds says of how its
/// hold ended, as its line says it, oldest first.
pub(super) fn ended(starts: &Starts, hold: (&str, &str)) -> Vec<Value> {
    let book = starts.lock();
    let of =
        |one: &&Kept| (one.machine.as_deref(), one.held.as_deref()) == (Some(hold.0), Some(hold.1));
    (book.lines().filter(of))
        .map(|one| serde_json::to_value(one).expect("a line")["ended"].clone())
        .collect()
}

/// The lines of the book's file in `dir`, each as JSON.
fn lines(dir: &tempfile::TempDir) -> Vec<Value> {
    let text = std::fs::read_to_string(dir.path().join("starts.jsonl")).expect("the book");
    (text.lines())
        .map(|line| serde_json::from_str(line).expect("a line of JSON"))
        .collect()
}

/// The outcome a holder kept of a hold whose program ended as
/// `how` says, by its `code` or its `signal`.
fn outcome(how: &Value) -> Outcome {
    let mut kept = json!({
        "id": LEFT.1,
        "command": ["pi"],
        "since": "2026-01-01T00:00:00Z",
        "at": "2026-01-01T00:00:04Z",
    });
    for key in ["code", "signal"] {
        kept[key] = how[key].clone();
    }
    serde_json::from_value(kept).expect("an outcome")
}

/// Has `starts` look at the holds on `machine` that ended untold, as
/// a node does at its first judgement, reading of each hold the end
/// `kept` holds for it, and answers the holds it asked that of, in
/// the order it asked, no holder of any of them running.
fn looks(starts: &Starts, machine: &str, kept: &[(&str, Ended)]) -> Vec<String> {
    looks_while(starts, machine, &[], kept)
}

/// Has `starts` look as [`looks`] says while the holders of the
/// holds `run` still run, as a node does each time it judges its
/// sessions. The one place these tests ask it.
pub(super) fn looks_while(
    starts: &Starts,
    machine: &str,
    run: &[&str],
    kept: &[(&str, Ended)],
) -> Vec<String> {
    // The book is told of no holder that runs.
    let _ = run;
    let asked = std::cell::RefCell::new(Vec::new());
    starts.looks_once(machine, |held| {
        asked.borrow_mut().push(held.to_owned());
        let of_it = |(of, _): &&(&str, Ended)| *of == held;
        kept.iter().find(of_it).map(|(_, ended)| *ended)
    });
    asked.into_inner()
}

/// How a hold ended as the book reads it of the outcome its holder
/// `kept` alone, as a line says it, or null where it reads none.
fn kept_alone(kept: &Outcome) -> Value {
    serde_json::to_value(Ended::kept(kept)).expect("an end, or none")
}

/// An end four seconds after a hold began, its program leaving
/// with the code 78.
pub(super) const LEFT_EARLY: Ended = Ended {
    after_ms: 4_000,
    exit: Some(78),
    signal: None,
};

// A start is answered the moment its holder holds, so a program that
// leaves four seconds later ends a hold nobody is told of: its start
// says how it ended.
#[test]
fn a_hold_no_session_named_says_how_it_ended_on_its_newest_start() {
    let (_dir, starts) = book();
    started(&starts, asked(By::Person, NOW), LEFT.0, LEFT.1);
    started(&starts, asked(By::Person, NOW + 1), BESIDE.0, BESIDE.1);

    ends(&starts, LEFT, 4_000, 78);

    assert_eq!(
        ended(&starts, LEFT),
        [json!({"after_ms": 4_000, "exit": 78})],
        "the start of the hold that ended says how long it held and the code it left with"
    );
    assert_eq!(
        ended(&starts, BESIDE),
        [Value::Null],
        "a start of another hold on that machine says nothing of it"
    );
}

// A hold a session named is told of by that session's own end.
#[test]
fn a_hold_a_session_named_says_no_end_on_its_start() {
    let (dir, starts) = book();
    started(&starts, asked(By::Person, NOW), LEFT.0, LEFT.1);
    present(&starts, &[("s-1", Some(LEFT))], NOW + 1);

    ends(&starts, LEFT, 4_000, 78);

    assert_eq!(
        ended(&starts, LEFT),
        [Value::Null],
        "the start keeps the session that named its hold, so it says no end"
    );
    let said = lines(&dir);
    let told = said.iter().filter(|line| line.get("ended").is_some());
    assert_eq!(told.count(), 0, "and the file is told of no end: {said:?}");
}

// A holder ends once; whatever tells the book again changes nothing.
#[test]
fn an_end_is_said_once_and_the_first_stands() {
    let (dir, starts) = book();
    started(&starts, asked(By::Person, NOW), LEFT.0, LEFT.1);

    ends(&starts, LEFT, 4_000, 78);
    ends(&starts, LEFT, 9_000, 1);

    assert_eq!(
        ended(&starts, LEFT),
        [json!({"after_ms": 4_000, "exit": 78})],
        "the start says the end it was told first"
    );
    let said = lines(&dir);
    let told = said.iter().filter(|line| line.get("ended").is_some());
    assert_eq!(
        told.count(),
        1,
        "and the file says it on one line: {said:?}"
    );
}

// A start refused began no hold, whatever hold its line names.
#[test]
fn a_start_refused_says_no_end() {
    let (_dir, starts) = book();
    let refused = landed(asked(By::Person, NOW), LEFT.0, LEFT.1);
    _ = starts.refuse(refused, "its session is parked".to_owned());

    ends(&starts, LEFT, 4_000, 78);

    assert_eq!(
        ended(&starts, LEFT),
        [Value::Null],
        "a line that says it was refused says no end of a hold it never began"
    );
}

// A start refused while another is landing takes no end told before
// it either, whatever hold its line names.
#[test]
fn a_start_refused_takes_no_end_told_before_it() {
    let (dir, starts) = book();
    let _landing = starts.admit(asked(By::Person, NOW)).expect("it may start");
    ends(&starts, LEFT, 3, 127);

    let refused = landed(asked(By::Person, NOW + 1), LEFT.0, LEFT.1);
    _ = starts.refuse(refused, "its session is parked".to_owned());

    let said = lines(&dir);
    let [refused] = said.as_slice() else {
        panic!("the refused start's line alone is written: {said:?}")
    };
    assert_eq!(
        refused.get("ended"),
        None,
        "a refused start's line says no end told before it: {said:?}"
    );
}

// An end's own line is how the file says it without a kept line
// written again, and a node started again reads it back; the line
// counts toward what the file grew by, as a start's does.
#[test]
fn the_file_says_an_end_on_a_line_of_its_own_and_reads_it_back() {
    let (dir, starts) = book();
    started(&starts, asked(By::Person, NOW), LEFT.0, LEFT.1);

    ends(&starts, LEFT, 4_000, 78);

    let said = lines(&dir);
    assert_eq!(
        said.last(),
        Some(&json!({"ended": {"machine": LEFT.0, "held": LEFT.1, "after_ms": 4_000, "exit": 78}})),
        "the file's last line says the hold and how it ended: {said:?}"
    );
    assert_eq!(said.len(), 2, "after the start's own line alone: {said:?}");
    let length = std::fs::metadata(dir.path().join("starts.jsonl")).expect("the book");
    assert_eq!(
        starts.lock().written,
        length.len(),
        "the line counts toward what the file grew by"
    );
    let back = Starts::at(dir.path().join("starts.jsonl"));
    assert_eq!(
        ended(&back, LEFT),
        [json!({"after_ms": 4_000, "exit": 78})],
        "and read back, the start says the end as before"
    );
}

// A line of the file is read by the rule the book keeps an end by:
// the newest start of its hold above it says it, an end by a signal
// as one by a code, the first read of it standing, and one with no
// such start above it is passed over.
#[test]
fn an_end_read_back_is_said_by_the_newest_start_of_its_hold_above_it() {
    let dir = tempfile::tempdir().expect("a folder");
    let file = dir.path().join("starts.jsonl");
    let start = |hold: (&str, &str), at: i64| {
        let start = landed(asked(By::Person, at), hold.0, hold.1);
        serde_json::to_string(&start).expect("a line")
    };
    let end = |hold: (&str, &str), how: Value| {
        let mut on = json!({"machine": hold.0, "held": hold.1});
        for (key, value) in how.as_object().expect("an end's keys") {
            on[key] = value.clone();
        }
        json!({ "ended": on }).to_string()
    };
    let text = [
        start(LEFT, NOW),
        start(LEFT, NOW + 1),
        end(BESIDE, json!({"after_ms": 7, "exit": 1})),
        end(LEFT, json!({"after_ms": 12, "signal": 9})),
        end(LEFT, json!({"after_ms": 99, "exit": 2})),
        start(BESIDE, NOW + 2),
    ];
    std::fs::write(&file, format!("{}\n", text.join("\n"))).expect("a book");

    let starts = Starts::at(file);

    assert_eq!(
        ended(&starts, LEFT),
        [Value::Null, json!({"after_ms": 12, "signal": 9})],
        "the newest start of the hold above the line says the first end read of it, and the \
         older none"
    );
    assert_eq!(
        ended(&starts, BESIDE),
        [Value::Null],
        "an end with no start of its hold above it is passed over, whatever comes after"
    );
}

// A file written whole says an end on its start and reads back the
// same.
#[test]
fn a_file_written_whole_says_an_end_on_its_start_and_on_no_line_of_its_own() {
    let (dir, starts) = book();
    started(&starts, asked(By::Person, NOW), LEFT.0, LEFT.1);
    ends(&starts, LEFT, 4_000, 78);

    let written = starts.write_whole(&starts.lock());

    assert!(written.is_ok(), "the file is written whole: {written:?}");
    let said = lines(&dir);
    let [start] = said.as_slice() else {
        panic!("the start's line alone is written: {said:?}")
    };
    assert_eq!(
        start["ended"],
        json!({"after_ms": 4_000, "exit": 78}),
        "the start's line says how its hold ended: {said:?}"
    );
    let back = Starts::at(dir.path().join("starts.jsonl"));
    assert_eq!(
        ended(&back, LEFT),
        [json!({"after_ms": 4_000, "exit": 78})],
        "and read back, the start says the end as before"
    );
}

// A hold may be started a second time under its id: the end of the
// first is the first's, and the start after it says none.
#[test]
fn a_hold_started_again_says_no_end_of_the_start_before_it() {
    let (dir, starts) = book();
    started(&starts, asked(By::Person, NOW), LEFT.0, LEFT.1);
    ends(&starts, LEFT, 4_000, 78);

    started(&starts, asked(By::Person, NOW + 1), LEFT.0, LEFT.1);

    let both = [json!({"after_ms": 4_000, "exit": 78}), Value::Null];
    assert_eq!(
        ended(&starts, LEFT),
        both,
        "the older start keeps the end it was told, and the newer says none"
    );
    let back = Starts::at(dir.path().join("starts.jsonl"));
    assert_eq!(
        ended(&back, LEFT),
        both,
        "and read back, each says as before"
    );
}

// The node keeps a start's line once the start is answered, and a
// program its launcher can't find is gone before that.
#[test]
fn an_end_told_before_its_start_lands_is_said_on_its_line() {
    let (dir, starts) = book();
    let landing = starts.admit(asked(By::Person, NOW)).expect("it may start");

    ends(&starts, LEFT, 3, 127);
    starts.keep(landing, Ok((LEFT.0.to_owned(), LEFT.1.to_owned())), 0);

    assert_eq!(
        ended(&starts, LEFT),
        [json!({"after_ms": 3, "exit": 127})],
        "the start that lands as the hold says the end told before it landed"
    );
    let said = lines(&dir);
    let [start] = said.as_slice() else {
        panic!("the start's line alone is written: {said:?}")
    };
    assert_eq!(
        start["ended"],
        json!({"after_ms": 3, "exit": 127}),
        "and its line says it as it is first written: {said:?}"
    );
}

// An end of a hold the book holds no start of is held only while a
// start is landing: with none, no line is coming for it.
#[test]
fn an_end_told_while_no_start_is_landing_is_kept_nowhere() {
    let (_dir, starts) = book();

    ends(&starts, LEFT, 3, 127);
    started(&starts, asked(By::Person, NOW), LEFT.0, LEFT.1);

    assert_eq!(
        ended(&starts, LEFT),
        [Value::Null],
        "a start of that hold kept after says no end told when none was landing"
    );
}

// What is held for landing starts goes once the last of them lands
// as another hold.
#[test]
fn an_end_held_for_a_landing_start_is_let_go_once_none_is_landing() {
    let (_dir, starts) = book();
    let landing = starts.admit(asked(By::Person, NOW)).expect("it may start");
    ends(&starts, LEFT, 3, 127);

    starts.keep(landing, Ok((BESIDE.0.to_owned(), BESIDE.1.to_owned())), 0);
    started(&starts, asked(By::Person, NOW + 1), LEFT.0, LEFT.1);

    assert_eq!(
        ended(&starts, BESIDE),
        [Value::Null],
        "the start that landed as another hold says nothing of that end"
    );
    assert_eq!(
        ended(&starts, LEFT),
        [Value::Null],
        "and a start of the hold kept once none was landing says none either"
    );
}

// The ends held for landing starts are bounded: past the most, the
// oldest goes.
#[test]
fn the_ends_held_for_landing_starts_are_the_newest_sixty_four() {
    let (_dir, starts) = book();
    let mut landing = Vec::new();
    for at in 0..3 {
        landing.push(
            starts
                .admit(asked(By::Person, NOW + at))
                .expect("it may start"),
        );
    }
    let hold = |one: u64| format!("h-{one}");
    for one in 0..=64 {
        ends(&starts, ("tern", &hold(one)), one, 1);
    }

    for (one, landing) in [0, 1, 64].into_iter().zip(landing) {
        starts.keep(landing, Ok(("tern".to_owned(), hold(one))), 0);
    }

    assert_eq!(
        ended(&starts, ("tern", &hold(0))),
        [Value::Null],
        "the end told first of sixty-five is held no more, so its start says none"
    );
    assert_eq!(
        ended(&starts, ("tern", &hold(1))),
        [json!({"after_ms": 1, "exit": 1})],
        "the second of them is the oldest held"
    );
    assert_eq!(
        ended(&starts, ("tern", &hold(64))),
        [json!({"after_ms": 64, "exit": 1})],
        "and the last told is held"
    );
}

// Holds may end as fast as a session begins them, so a file that
// can't be told is said of once, and what went unsaid is counted
// once it is told one again; where the one said was all, nothing is
// counted.
#[test]
fn an_end_the_file_cant_be_told_is_said_once_and_the_rest_counted() {
    let (dir, starts) = book();
    let file = dir.path().join("starts.jsonl");
    let holds = ["h-1", "h-2", "h-3", "h-4"];
    for (at, held) in (0..).zip(holds) {
        started(&starts, asked(By::Person, NOW + at), "tern", held);
    }
    let unkept = || crate::lines::said_holding("ended isn't kept in").len();
    let counted = || crate::lines::said_holding("is told how a hold a start began ended again");
    std::fs::remove_file(&file).expect("the book's file goes");
    std::fs::create_dir(&file).expect("a folder stands where it was");

    for held in &holds[..3] {
        ends(&starts, ("tern", held), 4_000, 78);
    }

    assert_eq!(
        unkept(),
        1,
        "the first of three the file can't take is said"
    );
    assert_eq!(
        counted(),
        Vec::<String>::new(),
        "and nothing is counted yet"
    );
    for held in &holds[..3] {
        assert_eq!(
            ended(&starts, ("tern", held)),
            [json!({"after_ms": 4_000, "exit": 78})],
            "the start of {held} keeps its end while the node runs"
        );
    }

    std::fs::remove_dir(&file).expect("the folder goes");
    let [.., fourth] = holds;
    ends(&starts, ("tern", fourth), 4_000, 78);

    assert_eq!(
        unkept(),
        1,
        "nothing more is said of a file that can't be told"
    );
    let counted = counted();
    let [line] = counted.as_slice() else {
        panic!("one line counts what went unsaid: {counted:?}")
    };
    assert!(
        line.contains("since the one that was said: 2."),
        "the two after the first are counted: {line}"
    );
    assert_eq!(lines(&dir).len(), 1, "and the file holds the one it took");

    std::fs::remove_file(&file).expect("the book's file goes");
    std::fs::create_dir(&file).expect("a folder stands where it was");
    started(&starts, asked(By::Person, NOW + 9), "tern", "h-5");
    ends(&starts, ("tern", "h-5"), 4_000, 78);

    assert_eq!(
        unkept(),
        2,
        "a file that turns unwritable again is said of again"
    );

    std::fs::remove_dir(&file).expect("the folder goes");
    started(&starts, asked(By::Person, NOW + 10), "tern", "h-6");
    ends(&starts, ("tern", "h-6"), 4_000, 78);

    let again = crate::lines::said_holding("is told how a hold a start began ended again");
    assert_eq!(
        again.len(),
        1,
        "one that was said leaves nothing to count: {again:?}"
    );
}

// How a hold ended is its program's to say, which its holder keeps
// as the hold's outcome; where the holder kept none, how the holder
// itself ended is all that is known.
#[test]
fn an_end_is_read_of_the_outcome_kept_and_of_the_holder_where_none_was() {
    let left = |code: i32| Some(ExitStatus::from_raw(code << 8));
    let killed = |signal: i32| Some(ExitStatus::from_raw(signal));
    let after = Duration::from_millis(4_000);
    let table = [
        (
            Some(json!({"code": 78})),
            left(0),
            json!({"after_ms": 4_000, "exit": 78}),
        ),
        (
            Some(json!({"signal": 15})),
            left(0),
            json!({"after_ms": 4_000, "signal": 15}),
        ),
        (
            Some(json!({"code": 1, "signal": 15})),
            None,
            json!({"after_ms": 4_000, "exit": 1}),
        ),
        (Some(json!({})), left(3), json!({"after_ms": 4_000})),
        (None, left(3), json!({"after_ms": 4_000, "exit": 3})),
        (None, killed(9), json!({"after_ms": 4_000, "signal": 9})),
        (None, None, json!({"after_ms": 4_000})),
    ];

    for (kept, status, wanted) in table {
        let kept = kept.as_ref().map(outcome);
        assert_eq!(
            read(kept.as_ref(), status, after),
            wanted,
            "an outcome kept as {kept:?} and a holder ended as {status:?} read so"
        );
    }
    assert_eq!(
        read(None, None, Duration::from_micros(900)),
        json!({"after_ms": 0}),
        "part of a millisecond is none"
    );
}

// A node tells its book of a hold as the hold's holder ends, so a
// hold that ended while no node ran is told by nobody: a node
// started again asks what each such hold's holder kept, and its
// start says the end as if it had been told.
#[test]
fn a_look_says_the_end_of_a_hold_that_ended_untold() {
    let (dir, starts) = book();
    started(&starts, asked(By::Person, NOW), LEFT.0, LEFT.1);
    started(&starts, asked(By::Person, NOW + 1), BESIDE.0, BESIDE.1);

    let asked_of = looks(&starts, LEFT.0, &[(LEFT.1, LEFT_EARLY)]);

    assert_eq!(
        asked_of,
        [BESIDE.1, LEFT.1],
        "each hold on the machine whose start says no session and no end is asked of once"
    );
    assert_eq!(
        ended(&starts, LEFT),
        [json!({"after_ms": 4_000, "exit": 78})],
        "the start of the hold whose outcome was kept says how it ended"
    );
    assert_eq!(
        ended(&starts, BESIDE),
        [Value::Null],
        "a hold no outcome is kept of says no end: it may run still"
    );
    let said = lines(&dir);
    assert_eq!(
        said.last(),
        Some(&json!({"ended": {
            "machine": LEFT.0, "held": LEFT.1, "after_ms": 4_000, "exit": 78,
        }})),
        "the file says the end on a line of its own, as one told by a holder"
    );
}

// What already says how it stands is asked of nothing: a hold a
// session named, one whose end was told, a start refused, and a
// hold on another machine, whose holder keeps nothing here.
#[test]
fn a_look_asks_nothing_of_a_hold_that_says_how_it_stands_or_is_another_machines() {
    let (_dir, starts) = book();
    started(&starts, asked(By::Person, NOW), LEFT.0, LEFT.1);
    present(&starts, &[("s-1", Some(LEFT))], NOW + 1);
    started(&starts, asked(By::Person, NOW + 2), BESIDE.0, BESIDE.1);
    ends(&starts, BESIDE, 9_000, 1);
    started(&starts, asked(By::Person, NOW + 3), "kestrel", "h-far");

    let kept = [
        (LEFT.1, LEFT_EARLY),
        (BESIDE.1, LEFT_EARLY),
        ("h-far", LEFT_EARLY),
    ];
    let asked_of = looks(&starts, LEFT.0, &kept);

    assert_eq!(
        asked_of,
        Vec::<String>::new(),
        "no hold on tern is left to ask of, and kestrel's is not tern's to read"
    );
    assert_eq!(
        ended(&starts, LEFT),
        [Value::Null],
        "the hold a session named says no end"
    );
    assert_eq!(
        ended(&starts, BESIDE),
        [json!({"after_ms": 9_000, "exit": 1})],
        "the end its holder told stands"
    );
    assert_eq!(
        ended(&starts, ("kestrel", "h-far")),
        [Value::Null],
        "a hold on another machine says no end by this look"
    );
}

// A hold is judged by its newest start alone, as an end told of it
// is kept: where that start keeps a session the hold is asked of
// nothing, though an older start of it keeps none, and where it
// keeps none the hold is asked of once and the newest says the end.
#[test]
fn a_look_judges_a_hold_started_twice_by_its_newest_start() {
    let (_dir, starts) = book();
    started(&starts, asked(By::Person, NOW), LEFT.0, LEFT.1);
    started(&starts, asked(By::Person, NOW + 1), LEFT.0, LEFT.1);
    started(&starts, asked(By::Person, NOW + 2), BESIDE.0, BESIDE.1);
    started(&starts, asked(By::Person, NOW + 3), BESIDE.0, BESIDE.1);
    present(&starts, &[("s-1", Some(BESIDE))], NOW + 4);

    let kept = [(LEFT.1, LEFT_EARLY), (BESIDE.1, LEFT_EARLY)];
    let asked_of = looks(&starts, LEFT.0, &kept);

    assert_eq!(
        asked_of,
        [LEFT.1],
        "the hold started twice is asked of once, and the one whose newest start keeps \
         a session not at all"
    );
    assert_eq!(
        ended(&starts, LEFT),
        [Value::Null, json!({"after_ms": 4_000, "exit": 78})],
        "the newest start of the hold says the end, and the older one nothing"
    );
    assert_eq!(
        ended(&starts, BESIDE),
        [Value::Null, Value::Null],
        "neither start of the hold a session named says an end"
    );
}

// The look is a node's first, of what ended while none ran: from
// then on each hold's holder tells its end, so a second look asks
// nothing, whatever is kept by then.
#[test]
fn a_book_looks_once_and_asks_nothing_the_second_time() {
    let (_dir, starts) = book();
    started(&starts, asked(By::Person, NOW), LEFT.0, LEFT.1);

    let first = looks(&starts, LEFT.0, &[]);
    let second = looks(&starts, LEFT.0, &[(LEFT.1, LEFT_EARLY)]);

    assert_eq!(first, [LEFT.1], "the first look asks of the hold");
    assert_eq!(
        second,
        Vec::<String>::new(),
        "the second look asks of nothing"
    );
    assert_eq!(
        ended(&starts, LEFT),
        [Value::Null],
        "so the start says no end by a second look"
    );
}

// An outcome says when its hold began and when it ended, so an end
// read of it alone counts between the two; one whose times don't
// read, or that says it ended before it began, says no end.
#[test]
fn an_end_read_of_an_outcome_alone_counts_from_when_its_hold_began() {
    let left = outcome(&json!({"code": 78}));
    let killed = outcome(&json!({"signal": 9}));
    let unread = Outcome {
        at: "soon".to_owned(),
        ..left.clone()
    };
    let before = Outcome {
        at: "2025-12-31T23:59:59Z".to_owned(),
        ..left.clone()
    };
    let unbegun = Outcome {
        since: "once".to_owned(),
        ..left.clone()
    };

    assert_eq!(
        kept_alone(&left),
        json!({"after_ms": 4_000, "exit": 78}),
        "the code its program left with, four seconds after the hold began"
    );
    assert_eq!(
        kept_alone(&killed),
        json!({"after_ms": 4_000, "signal": 9}),
        "the signal that ended its program, four seconds after the hold began"
    );
    assert_eq!(
        kept_alone(&unread),
        Value::Null,
        "an outcome whose end is no time says no end"
    );
    assert_eq!(
        kept_alone(&before),
        Value::Null,
        "an outcome that says it ended before it began says no end"
    );
    assert_eq!(
        kept_alone(&unbegun),
        Value::Null,
        "an outcome whose beginning is no time says no end"
    );
}
