//! The sessions that name a hold, in the book: read back from the
//! file's lines, said on their start once the file is written whole,
//! and what a start that keeps one is owed while the session lives.

use serde_json::{Value, json};

use super::bounded::landed;
use super::*;

/// A hold on wren the book has no start of, where a session carried
/// on runs.
const FAR: (&str, &str) = ("wren", "h-far");

/// A hold on tern an agent in the strict fence started.
const STRICTLY: (&str, &str) = ("tern", "h-strict");

/// What the log says once of `s-1`, kept on [`LIVE`], naming
/// [`STRICTLY`] after.
const LATER_SAID: &str = "the session \"s-1\" names tern's hold h-strict, and this node's book of \
     starts keeps it on a start of tern's hold h-live, which it named before, and on no start \
     of tern's hold h-strict, whose newest start doesn't say it brought \"s-1\" in or back. \
     Nothing was changed: \"s-1\" is found by the starts that keep it and by those of the \
     hold it is asked in. This is said once of each session while this node holds its \
     presence.";

/// A book holding [`ospreys`] start of [`LIVE`], which keeps `s-1`,
/// and a strict agent's start of [`STRICTLY`] after it.
fn kept_before_a_strict_start() -> (tempfile::TempDir, Starts) {
    let (dir, starts) = book();
    started(&starts, ospreys(NOW), LIVE.0, LIVE.1);
    let strict = asked(By::Agent(Kind::Strict), NOW + 1);
    started(&starts, strict, STRICTLY.0, STRICTLY.1);
    present(&starts, &[("s-1", Some(LIVE))], NOW + 2);
    (dir, starts)
}

/// Tells `starts` each session the node holds a presence of at
/// `now`, by its id, with the hold it names where it names one, as
/// the node does each time it judges its sessions. The one place
/// these tests say it.
pub(super) fn present(starts: &Starts, sessions: &[(&str, Option<(&str, &str)>)], now: i64) {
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

/// Names [`LIVE`] by eight sessions, `s-1` to `s-8`, a millisecond
/// apart, then judges once more with `s-2` and `s-3` present no
/// more and `s-9` naming the hold: the sessions that judgement
/// left out.
fn a_ninth_named(starts: &Starts) -> Vec<String> {
    let named: Vec<String> = (1..=8).map(|one| format!("s-{one}")).collect();
    for (at, session) in (0..).zip(&named) {
        present(starts, &[(session.as_str(), Some(LIVE))], NOW + at);
    }
    let still: Vec<(&str, Option<(&str, &str)>)> = ["s-1", "s-4", "s-5", "s-6", "s-7", "s-8"]
        .into_iter()
        .map(|session| (session, None))
        .chain([("s-9", Some(LIVE))])
        .collect();
    let left_out = starts.names(still.iter().copied(), LATER);
    left_out.into_iter().map(|one| one.session).collect()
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

// An agent in a fence that is not strict reads quests as at home,
// so the hold it started is owed its running session as the
// person's is: its start gives a ninth a place.
#[test]
fn a_start_begun_in_a_fence_that_is_not_strict_gives_a_ninth_a_place() {
    let (_dir, starts) = book();
    started(&starts, asked(By::Agent(Kind::Fence), NOW), LIVE.0, LIVE.1);

    let left_out = a_ninth_named(&starts);

    assert!(
        left_out.is_empty(),
        "wanted no session left out of a hold begun in a fence: {left_out:?}"
    );
    assert_eq!(
        starts.strictest(FAR.0, FAR.1, Some("s-9")),
        Some(Kind::Fence),
        "wanted the ninth kept by the start, in the place of one present no more"
    );
    assert_eq!(
        starts.strictest(FAR.0, FAR.1, Some("s-2")),
        None,
        "wanted s-2, the one named longest ago of those present no more, let go"
    );
}

// The book says a session one of its starts began strict stays so,
// and a place freed would undo that: a session let go by the strict
// start that keeps it would read by a looser start of the hold it
// runs in next. So a start that began strict lets go of none, in
// the book and from a line of the file that says a place was taken.
#[test]
fn a_start_that_began_strict_lets_go_of_no_session_for_a_ninth() {
    let (dir, starts) = book();
    let file = dir.path().join("starts.jsonl");
    let (machine, held) = LIVE;
    started(&starts, asked(By::Agent(Kind::Strict), NOW), machine, held);

    let left_out = a_ninth_named(&starts);

    assert_eq!(
        left_out,
        ["s-9"],
        "wanted the ninth of a hold begun strict left out and said, two of its eight \
         being present no more"
    );
    let found = |book: &Starts, session: &str| book.strictest(FAR.0, FAR.1, Some(session));
    for (book, which) in [
        (&starts, "the book"),
        (&Starts::at(file.clone()), "read back"),
    ] {
        assert_eq!(
            found(book, "s-2"),
            Some(Kind::Strict),
            "wanted s-2, present no more, kept by the strict start still, in {which}"
        );
        assert_eq!(
            found(book, "s-9"),
            None,
            "wanted the ninth kept on no start, in {which}"
        );
    }
    let text = std::fs::read_to_string(&file).expect("the book");
    assert!(
        !text.contains("s-9"),
        "wanted no line of the file to say the ninth: {text}"
    );

    let taken = format!(
        "{{\"names\":{{\"machine\":\"{machine}\",\"held\":\"{held}\",\"session\":\"s-9\",\
         \"in_place_of\":\"s-2\"}}}}"
    );
    std::fs::write(&file, format!("{text}{taken}\n")).expect("a line more");
    let again = Starts::at(file);
    assert_eq!(
        found(&again, "s-2"),
        Some(Kind::Strict),
        "wanted a line that says a place taken on a strict start to take none"
    );
    assert_eq!(
        found(&again, "s-9"),
        None,
        "wanted that line's session kept nowhere, the strict start keeping its eight"
    );
}

// A hold that lives for days begins a session anew many times, so
// its eight places would fill with sessions that ended and leave the
// one that runs unkept. A ninth takes the place of the one named
// longest ago that is present no more, and the file says which, so
// a book read back keeps the same eight.
#[test]
fn a_ninth_session_takes_the_place_of_the_one_named_longest_ago_that_is_present_no_more() {
    let (_dir, file) = file_naming(&[]);
    let starts = Starts::at(file.clone());

    let left_out = a_ninth_named(&starts);

    assert!(
        left_out.is_empty(),
        "wanted no session left out, so none to say: {left_out:?}"
    );
    let found = |book: &Starts, session: &str| book.strictest(FAR.0, FAR.1, Some(session));
    let wanted = [("s-9", true), ("s-2", false), ("s-3", true), ("s-1", true)];
    for (session, kept) in wanted {
        assert_eq!(
            found(&starts, session).is_some(),
            kept,
            "wanted s-9 in the place of s-2, the one named longest ago of the two present no \
             more, with s-3 and s-1 kept still: {session}"
        );
    }
    let text = std::fs::read_to_string(&file).expect("the book");
    let (machine, held) = LIVE;
    let line = format!(
        "{{\"names\":{{\"machine\":\"{machine}\",\"held\":\"{held}\",\"session\":\"s-9\",\
         \"in_place_of\":\"s-2\"}}}}"
    );
    assert_eq!(
        text.lines().last(),
        Some(line.as_str()),
        "wanted the naming's line to say whose place it took"
    );
    let again = Starts::at(file.clone());
    for (session, kept) in wanted {
        assert_eq!(
            found(&again, session).is_some(),
            kept,
            "wanted the book read back to keep the same eight: {session}"
        );
    }
    let order = json!(["s-9", "s-8", "s-7", "s-6", "s-5", "s-4", "s-3", "s-1"]);
    for (book, which) in [
        (&starts, "the book that took it"),
        (&again, "the book read back"),
    ] {
        let written = book.write_whole(&book.lock());
        assert!(
            written.is_ok(),
            "wanted the file written whole: {written:?}"
        );
        let whole = std::fs::read_to_string(&file).expect("the book");
        let lines: Vec<Value> = (whole.lines())
            .map(|line| serde_json::from_str(line).expect("a line of JSON"))
            .collect();
        let [start] = lines.as_slice() else {
            panic!("wanted one line, the start's, and none of a naming: {whole}")
        };
        assert_eq!(
            start["session"], order,
            "wanted the eight newest first, the one that took a place the first, in {which}"
        );
    }

    let plain = line.replace("s-9", "s-10").replace("s-2", "s-0");
    let twice = line.replace("s-2", "s-3");
    std::fs::write(&file, format!("{text}{plain}\n{twice}\n")).expect("two lines more");
    let third = Starts::at(file);
    assert_eq!(
        found(&third, "s-10"),
        None,
        "wanted a naming in the place of one its start doesn't keep read as a plain naming, \
         which a start that keeps eight has no place for"
    );
    assert!(
        found(&third, "s-9").is_some(),
        "wanted the eight kept as they were under a plain naming with no place"
    );
    assert!(
        found(&third, "s-3").is_some(),
        "wanted a naming of a session its start keeps already to take nobody's place"
    );
}

// A carry is the book's own word that a start brought a session to
// its hold, written as the start was taken, so that start keeps the
// session whichever hold the session named before.
#[test]
fn a_start_that_says_it_carried_a_session_keeps_it_from_another_hold() {
    let (dir, starts) = book();
    started(&starts, ospreys(NOW), LIVE.0, LIVE.1);
    present(&starts, &[("s-1", Some(LIVE))], NOW);
    let carries = Kept {
        carried: Some("s-1".to_owned()),
        ..asked(By::Person, NOW + 1)
    };
    started(&starts, carries, FAR.0, FAR.1);

    present(&starts, &[("s-1", Some(FAR))], NOW + 2);

    let file = std::fs::read_to_string(dir.path().join("starts.jsonl")).expect("the book");
    let named = file.lines().filter(|line| line.contains("\"names\""));
    assert_eq!(
        named.count(),
        2,
        "each of the two holds keeps it, by a line of the file each: {file}"
    );
}

// A hold started a second time under its id is the same hold, so
// its newer start keeps a session its older one kept.
#[test]
fn a_hold_started_again_keeps_on_its_newest_start_a_session_its_older_one_kept() {
    let (_dir, starts) = book();
    started(&starts, asked(By::Person, NOW), LIVE.0, LIVE.1);
    present(&starts, &[("s-1", Some(LIVE))], NOW);
    let strict = asked(By::Agent(Kind::Strict), NOW + 1);
    started(&starts, strict, LIVE.0, LIVE.1);

    present(&starts, &[("s-1", Some(LIVE))], NOW + 2);

    assert_eq!(
        starts.strictest(FAR.0, FAR.1, Some("s-1")),
        Some(Kind::Strict),
        "the newer start of the hold it names keeps it too, and began strict"
    );
}

// A presence is its writer's word, so one written under a session's
// id may name any hold on its machine: the session stays on the hold
// it named first, a hold started strict that it names later makes
// it strict nowhere else, and the log says once what was not kept.
#[test]
fn a_session_is_kept_on_the_hold_it_named_first_and_on_none_it_names_later() {
    let (dir, starts) = kept_before_a_strict_start();

    present(&starts, &[("s-1", Some(STRICTLY))], NOW + 3);
    present(&starts, &[("s-1", Some(STRICTLY))], NOW + 4);

    assert_eq!(
        starts.strictest(FAR.0, FAR.1, Some("s-1")),
        Some(Kind::Fence),
        "it is found by the start of the hold it named first, and not the strict one"
    );
    let file = std::fs::read_to_string(dir.path().join("starts.jsonl")).expect("the book");
    let named: Vec<&str> = (file.lines())
        .filter(|line| line.contains("\"names\""))
        .collect();
    let first = r#"{"names":{"machine":"tern","held":"h-live","session":"s-1"}}"#;
    assert_eq!(
        named,
        [first],
        "the file says its first naming and no other: {file}"
    );
    let said = crate::lines::said_holding("which it named before");
    assert_eq!(said, [LATER_SAID], "said once, over two judgements");
}

// The line is said once of a session while the node holds its
// presence: one that went and came back is another telling.
#[test]
fn a_later_naming_is_said_again_once_the_sessions_presence_went_and_came_back() {
    let (_dir, starts) = kept_before_a_strict_start();
    present(&starts, &[("s-1", Some(STRICTLY))], NOW + 3);
    present(&starts, &[], NOW + 4);

    present(&starts, &[("s-1", Some(STRICTLY))], NOW + 5);

    let said = crate::lines::said_holding("which it named before");
    assert_eq!(
        said,
        [LATER_SAID, LATER_SAID],
        "said of each time the node held its presence anew"
    );
}

// Two presences of one id, here and on another machine, may name
// two holds at one judgement: the session is kept on one of them.
#[test]
fn a_session_naming_two_holds_at_one_judgement_is_kept_on_one() {
    let (dir, starts) = book();
    started(&starts, ospreys(NOW), LIVE.0, LIVE.1);
    started(&starts, asked(By::Person, NOW + 1), GONE.0, GONE.1);

    present(
        &starts,
        &[("s-1", Some(LIVE)), ("s-1", Some(GONE))],
        NOW + 2,
    );

    let file = std::fs::read_to_string(dir.path().join("starts.jsonl")).expect("the book");
    let named = file.lines().filter(|line| line.contains("\"names\""));
    assert_eq!(
        named.count(),
        1,
        "one hold keeps it, by one line of the file: {file}"
    );
}

// A start's word of a carry is of one session: it keeps no other
// that named a hold before its own.
#[test]
fn a_start_that_carried_another_session_keeps_none_that_named_a_hold_before() {
    let (_dir, starts) = book();
    started(&starts, ospreys(NOW), LIVE.0, LIVE.1);
    present(&starts, &[("s-1", Some(LIVE))], NOW);
    let carries = Kept {
        carried: Some("s-2".to_owned()),
        ..asked(By::Agent(Kind::Strict), NOW + 1)
    };
    started(&starts, carries, FAR.0, FAR.1);

    present(&starts, &[("s-1", Some(FAR))], NOW + 2);

    assert_eq!(
        starts.strictest(GONE.0, GONE.1, Some("s-1")),
        Some(Kind::Fence),
        "the strict start that carried s-2 keeps no s-1, which named another hold first"
    );
}
