//! The sessions that name a hold, in the book: read back from the
//! file's lines, said on their start once the file is written whole,
//! and what a start that keeps one is owed while the session lives.

use serde_json::{Value, json};

use super::bounded::landed;
use super::*;

/// A hold on wren the book has no start of, where a session carried
/// on runs.
const FAR: (&str, &str) = ("wren", "h-far");

/// Tells `starts` each session the node holds a presence of at
/// `now`, by its id, with the hold it names where it names one. The
/// one place these tests say it, so they stand on the code from
/// before the book kept a session, which is told nothing here.
fn present(starts: &Starts, sessions: &[(&str, Option<(&str, &str)>)], now: i64) {
    _ = starts.names(sessions.iter().copied(), now);
}

/// A file holding the person's start of [`LIVE`] and a line for each
/// of `namings` after it, each a machine, a hold and a session.
fn file_naming(namings: &[(&str, &str, &str)]) -> (tempfile::TempDir, std::path::PathBuf) {
    let dir = tempfile::tempdir().expect("a folder");
    let file = dir.path().join("starts.jsonl");
    let start = landed(asked(By::Person, NOW), LIVE.0, LIVE.1);
    let mut lines = serde_json::to_string(&start).expect("a line");
    for (machine, held, session) in namings {
        let naming = json!({"names": {"machine": machine, "held": held, "session": session}});
        lines.push('\n');
        lines.push_str(&naming.to_string());
    }
    std::fs::write(&file, format!("{lines}\n")).expect("a book");
    (dir, file)
}

// A node started again knows of no naming before it, and the session
// a start began may name that hold no more by then: what the file
// said of it is what the book has.
#[test]
fn a_naming_read_back_is_kept_on_the_newest_start_of_its_hold_above_it() {
    let namings = [
        (LIVE.0, LIVE.1, "s-1"),
        (LIVE.0, LIVE.1, "s-2"),
        (GONE.0, GONE.1, "s-3"),
    ];
    let (_dir, file) = file_naming(&namings);

    let starts = Starts::at(file);

    for session in ["s-1", "s-2"] {
        assert_eq!(
            starts.strictest(FAR.0, FAR.1, Some(session)),
            Some(Kind::None),
            "{session} named the hold the person started, so it is found by that start"
        );
    }
    assert_eq!(
        starts.strictest(FAR.0, FAR.1, Some("s-3")),
        None,
        "a naming of a hold the file holds no start of above it is kept nowhere"
    );
}

// A naming's own line is how the file says it without a kept line
// written again; a file written whole says it on its start, newest
// first, and reads back the same.
#[test]
fn a_file_written_whole_says_each_naming_on_its_start_and_on_no_line_of_its_own() {
    let namings = [(LIVE.0, LIVE.1, "s-1"), (LIVE.0, LIVE.1, "s-2")];
    let (_dir, file) = file_naming(&namings);
    let starts = Starts::at(file.clone());

    let written = starts.write_whole(&starts.lock());

    assert!(written.is_ok(), "the file is written whole: {written:?}");
    let text = std::fs::read_to_string(&file).expect("the book");
    let lines: Vec<Value> = (text.lines())
        .map(|line| serde_json::from_str(line).expect("a line of JSON"))
        .collect();
    let [start] = lines.as_slice() else {
        panic!("the start's line alone is written: {text}")
    };
    assert_eq!(
        start["session"],
        json!(["s-2", "s-1"]),
        "the start's line says the sessions that named its hold, newest first: {text}"
    );
    assert_eq!(
        Starts::at(file).strictest(FAR.0, FAR.1, Some("s-1")),
        Some(Kind::None),
        "and read back, the session is found by the start as before"
    );
}

// A hold may be started a second time under its id, and the program
// the older start began is gone by then: a session that names the
// hold now is one the newest start began.
#[test]
fn a_session_is_kept_on_the_newest_start_of_the_hold_it_names_alone() {
    let (_dir, starts) = book();
    let strict = asked(By::Agent(Kind::Strict), NOW);
    started(&starts, strict, LIVE.0, LIVE.1);
    started(&starts, asked(By::Person, NOW + 1), LIVE.0, LIVE.1);

    present(&starts, &[("s-1", Some(LIVE))], NOW + 2);

    assert_eq!(
        starts.strictest(FAR.0, FAR.1, Some("s-1")),
        Some(Kind::None),
        "the person's start, the newer, keeps it, and the strict one before it doesn't"
    );
}

// An id is its presence's own word, so the book keeps none longer
// than an id may be, and none of no bytes.
#[test]
fn a_session_whose_id_is_longer_than_an_id_may_be_is_kept_on_no_start() {
    let (_dir, starts) = book();
    started(&starts, asked(By::Person, NOW), LIVE.0, LIVE.1);
    let (most, longer) = ("s".repeat(128), "s".repeat(129));
    let named = [&most, &longer, ""].map(|id| (id, Some(LIVE)));

    present(&starts, &named, NOW);

    assert_eq!(
        starts.strictest(FAR.0, FAR.1, Some(&most)),
        Some(Kind::None),
        "an id of 128 bytes is kept"
    );
    for id in [longer.as_str(), ""] {
        assert_eq!(
            starts.strictest(FAR.0, FAR.1, Some(id)),
            None,
            "an id of {} bytes is kept nowhere",
            id.len()
        );
    }
}

// A session carried on between two worker machines names a hold the
// book never started, and the start that began it is all that says
// what fence it began in: that start outlasts the bound while the
// node holds the session's presence anywhere, and a day after.
#[test]
fn a_start_that_keeps_a_session_is_held_while_the_session_is_present_on_any_machine() {
    let (_dir, starts) = book();
    started(&starts, ospreys(NOW), LIVE.0, LIVE.1);
    present(&starts, &[("s-1", Some(LIVE))], NOW);
    crowded(&starts);
    let mut last = LATER;
    for half in 0..14 {
        last = LATER + half * (DAY / 2);
        present(&starts, &[("s-1", Some(FAR))], last);
        lives(&starts, &[], last);
    }
    assert_eq!(
        starts.strictest(FAR.0, FAR.1, Some("s-1")),
        Some(Kind::Fence),
        "a week on, the session is found by the start that began it, in its fence"
    );
    assert_eq!(past(&starts), [LIVE.1], "which is held past the bound");

    // Another session is present from here on, and not the one kept.
    present(&starts, &[("s-2", Some(FAR))], last + DAY - 1);
    lives(&starts, &[], last + DAY - 1);
    assert_eq!(
        past(&starts),
        [LIVE.1],
        "within a day of the last judgement that held the session's presence"
    );
    present(&starts, &[("s-2", Some(FAR))], last + DAY);
    lives(&starts, &[], last + DAY);
    assert!(
        past(&starts).is_empty(),
        "a day after it, with the session present no more, the start is let go"
    );
}

// A session present that names no hold at all keeps its start too:
// one out of reach, or between two holds, says none.
#[test]
fn a_start_is_held_by_a_session_present_that_names_no_hold() {
    let (_dir, starts) = book();
    started(&starts, ospreys(NOW), LIVE.0, LIVE.1);
    crowded(&starts);
    // Named once its start is past the bound, where it is kept too.
    present(&starts, &[("s-1", Some(LIVE))], LATER);
    for half in 0..6 {
        let at = LATER + half * (DAY / 2);
        present(&starts, &[("s-1", None)], at);
        lives(&starts, &[], at);
    }
    assert_eq!(
        past(&starts),
        [LIVE.1],
        "three days on, held by the presence of the session it keeps"
    );
}
