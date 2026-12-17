//! The first session that named a start's hold, kept on the start:
//! with its address and when, once, in the file and on the record.

use std::sync::Arc;

use serde_json::{Value, json};

use super::listed::held_as_told;
use super::names::present;
use super::*;
use crate::node::starts::lives::Stood;

/// The key [`LIVE`] is listed by.
const LIVE_KEY: &str = "start:tern/h-live";

/// When `s-1` names [`LIVE`]: fourteen seconds after [`ospreys`]
/// start of it was asked.
const NAMED: i64 = NOW + 14_000;

/// A book holding [`ospreys`] start of [`LIVE`], asked at [`NOW`].
fn asked_for() -> (tempfile::TempDir, Starts) {
    let (dir, starts) = book();
    started(&starts, ospreys(NOW), LIVE.0, LIVE.1);
    (dir, starts)
}

/// Has `session` name [`LIVE`] at `now` and the book keep what that
/// judgement found first, each session going by the address
/// `goes_by` gives it, as the node does at each judgement. The one
/// place these tests say it.
fn names_live(starts: &Starts, session: &str, goes_by: Option<&str>, now: i64) -> Vec<Stood> {
    present(starts, &[(session, Some(LIVE))], now);
    starts.keeps_first(|_| goes_by, now)
}

/// What the `start` kind's record of [`LIVE`] says of its first
/// session, null where it says none.
fn first_listed(starts: &Starts) -> Value {
    let listed = starts.records();
    let one = listed.get(LIVE_KEY).expect("the start is listed");
    one["first_session"].clone()
}

/// What [`names_live`] keeps of `s-1`, going by SKIFF1, at [`NAMED`].
fn skiffs_first() -> Value {
    json!({"session": "s-1", "address": "SKIFF1", "at": NAMED})
}

// A cell that asked for a cell heard that its holder held and no
// more: of 76 starts one book kept, none said which session came to
// stand in its hold, and a naming's line says no time and no
// address. The start keeps the first with both, and says who asked
// for it, so the node can tell them.
#[test]
fn the_first_session_to_name_a_starts_hold_is_kept_on_it_with_its_address_and_when() {
    let (_dir, starts) = asked_for();

    let stood = names_live(&starts, "s-1", Some("SKIFF1"), NAMED);

    let [one] = &stood[..] else {
        panic!("one start's hold was named first: {stood:?}");
    };
    assert_eq!(
        (one.machine.as_str(), one.held.as_str()),
        LIVE,
        "it is told by its machine and hold: {one:?}"
    );
    assert_eq!(
        json!(one.first),
        skiffs_first(),
        "with the session, the address it goes by and when: {one:?}"
    );
    assert_eq!(
        (one.asked_at, one.asked_by.as_deref(), one.title.as_deref()),
        (NOW, Some("OSPREY"), Some("Nets Mended")),
        "and when the start was asked, by which cell and as what: {one:?}"
    );
    assert_eq!(
        first_listed(&starts),
        skiffs_first(),
        "the start's record says it"
    );
}

// A hold's first session is one: another that names the hold after
// is no first, whether it comes at a later judgement or the first
// is asked kept again.
#[test]
fn a_hold_keeps_one_first_session_whoever_names_it_after() {
    let (_dir, starts) = asked_for();
    let first = names_live(&starts, "s-1", Some("SKIFF1"), NAMED);
    assert_eq!(first.len(), 1, "the first is kept: {first:?}");

    let again = starts.keeps_first(|_| Some("SKIFF1"), NAMED + 1);
    let second = names_live(&starts, "s-2", Some("WREN02"), NAMED + 2);

    assert_eq!(
        (again.len(), second.len()),
        (0, 0),
        "neither is told as a first: {again:?} {second:?}"
    );
    assert_eq!(
        first_listed(&starts),
        skiffs_first(),
        "and the record says the first as it was kept"
    );
}

// A start the person asked for has no cell to tell, and its record
// is where a launcher or a command reads who stands in its hold.
#[test]
fn a_start_the_person_asked_for_keeps_its_first_session_and_names_no_cell_to_tell() {
    let (_dir, starts) = book();
    started(&starts, asked(By::Person, NOW), LIVE.0, LIVE.1);

    let stood = names_live(&starts, "s-1", Some("SKIFF1"), NAMED);

    let asked_by: Vec<_> = stood.iter().map(|one| one.asked_by.as_deref()).collect();
    assert_eq!(asked_by, [None], "no cell asked for it: {stood:?}");
    assert_eq!(first_listed(&starts), skiffs_first(), "its record says it");
}

// A start asked on one machine for another is in two books, the
// asked node's and the one it was relayed to, and each keeps the
// first session as its presence reaches it. The cell that asked is
// told by the node it asked: the one relayed to names no cell, or
// the asker would hear of one session twice.
#[test]
fn a_start_relayed_here_keeps_its_first_session_and_names_no_cell_to_tell() {
    let (_dir, starts) = book();
    let said = crate::wire::Asked {
        by: Maker::Cell("OSPREY".to_owned()),
        at: NOW,
        words: None,
        surface: None,
        asking_session: None,
        gives: None,
        asker: None,
    };
    let relayed = Kept {
        relayed_from: Some("kestrel".to_owned()),
        asked: Some(said),
        ..asked(By::Person, NOW)
    };
    let asker = relayed.asked_to_tell().map(|asked| asked.by.clone());
    assert_eq!(
        asker,
        Some(Maker::Cell("OSPREY".to_owned())),
        "the relay's line names the cell that asked"
    );
    started(&starts, relayed, LIVE.0, LIVE.1);

    let stood = names_live(&starts, "s-1", Some("SKIFF1"), NAMED);

    let asked_by: Vec<_> = stood.iter().map(|one| one.asked_by.as_deref()).collect();
    assert_eq!(asked_by, [None], "the relaying node tells it: {stood:?}");
    assert_eq!(first_listed(&starts), skiffs_first(), "its record says it");
}

// An address is its presence's own word, so one that could be none
// is kept nowhere and told to nobody, and neither is a session the
// node holds no address of.
#[test]
fn a_session_whose_address_could_be_none_is_kept_as_no_first() {
    for goes_by in [None, Some("not an address"), Some("")] {
        let (_dir, starts) = asked_for();

        let stood = names_live(&starts, "s-1", goes_by, NAMED);

        assert_eq!(stood.len(), 0, "going by {goes_by:?}: {stood:?}");
        assert_eq!(
            first_listed(&starts),
            Value::Null,
            "going by {goes_by:?}, the record says none"
        );
    }
}

// A start that kept a session before the book kept any first, as
// every start an older node wrote, gains none: whichever session
// names its hold now, the book can't say it was the first.
#[test]
fn a_start_that_already_keeps_a_session_gains_no_first() {
    let dir = tempfile::tempdir().expect("a folder");
    let file = dir.path().join("starts.jsonl");
    let start = bounded::landed(ospreys(NOW), LIVE.0, LIVE.1);
    let naming = json!({"names": {"machine": LIVE.0, "held": LIVE.1, "session": "s-0"}});
    let lines = format!("{}\n{naming}\n", json!(start));
    std::fs::write(&file, lines).expect("a book an older node wrote");
    let starts = Starts::at(file);

    let stood = names_live(&starts, "s-1", Some("SKIFF1"), NAMED);

    assert_eq!(stood.len(), 0, "no first is told: {stood:?}");
    assert_eq!(first_listed(&starts), Value::Null, "nor listed");
}

// A node started again reads the first back from the line the book
// appended, and from the start's own row once the file is written
// whole, which holds no such line.
#[test]
fn a_first_session_is_read_back_from_its_line_and_from_a_file_written_whole() {
    let (dir, starts) = asked_for();
    let kept = names_live(&starts, "s-1", Some("SKIFF1"), NAMED);
    assert_eq!(kept.len(), 1, "the first is kept: {kept:?}");
    let file = dir.path().join("starts.jsonl");
    let lines = std::fs::read_to_string(&file).expect("the book's file");
    let line: Value = serde_json::from_str(lines.lines().last().expect("a line")).expect("JSON");
    assert_eq!(
        line,
        json!({"first": {"machine": LIVE.0, "held": LIVE.1, "session": "s-1",
                         "address": "SKIFF1", "at": NAMED}}),
        "the file's last line says the first"
    );

    let by_line = Starts::at(file.clone());
    assert_eq!(
        first_listed(&by_line),
        skiffs_first(),
        "read back by its line"
    );

    let written = by_line.write_whole(&by_line.lock());
    assert!(written.is_ok(), "the file is written whole: {written:?}");
    let whole = std::fs::read_to_string(&file).expect("the book's file");
    assert!(
        !whole.contains("\"first\""),
        "a file written whole holds no line of a first: {whole}"
    );
    let by_row = Starts::at(file);
    assert_eq!(
        first_listed(&by_row),
        skiffs_first(),
        "read back by its row"
    );
}

// A node that keeps no first for a while holds those noted in its
// memory: only so many wait, the newest, so a book told of holds
// named without end holds no more than those.
#[test]
fn only_the_newest_first_namings_wait_to_be_kept() {
    let (_dir, starts) = book();
    let many = 200;
    crowds(&starts, 0..many, NOW);
    for one in 0..many {
        let (session, held) = (format!("s-{one}"), crowd(one));
        present(&starts, &[(&session, Some(("kestrel", &held)))], NOW + 1);
    }

    let stood = starts.keeps_first(|_| Some("SKIFF1"), NAMED);

    let kept: Vec<&str> = stood.iter().map(|one| one.held.as_str()).collect();
    let noted: Vec<String> = (0..many).map(crowd).collect();
    assert!(
        (1..many).contains(&kept.len()),
        "fewer wait than were noted: {} of {many}",
        kept.len()
    );
    assert_eq!(
        kept,
        noted[many - kept.len()..],
        "and those kept are the newest noted, in their order"
    );
}

// Whoever watches the `start` kind hears of the first session as it
// is kept, and hears nothing of a judgement that kept none.
#[test]
fn the_kinds_watchers_are_told_as_a_holds_first_session_is_kept() {
    let (_dir, starts) = asked_for();
    let mut watch = starts.told();
    watch.mark_unchanged();

    let none = starts.keeps_first(|_| Some("SKIFF1"), NOW + 1);
    assert_eq!(none.len(), 0, "nothing named the hold: {none:?}");
    let before = watch.has_changed().expect("the book stands");
    let kept = names_live(&starts, "s-1", Some("SKIFF1"), NAMED);
    let after = watch.has_changed().expect("the book stands");

    assert_eq!(kept.len(), 1, "the first is kept: {kept:?}");
    assert_eq!(
        (before, after),
        (false, true),
        "told once a first is kept, and not before"
    );
}

// They are told with the book held, as of a start that lands, so
// no watcher reads the record as it stood before its first session
// was kept and holds it so until something else moves it.
#[test]
fn a_holds_first_session_is_told_while_the_book_is_held() {
    let (_dir, starts) = asked_for();
    let starts = Arc::new(starts);
    present(&starts, &[("s-1", Some(LIVE))], NAMED);

    let held = held_as_told(&starts, |starts| {
        _ = starts.keeps_first(|_| Some("SKIFF1"), NAMED);
    });

    assert_eq!(
        held,
        Some(true),
        "the first session was told to nobody (none), or with the book let go \
         (false), so a reading could come before it is kept"
    );
    assert_eq!(
        first_listed(&starts),
        skiffs_first(),
        "and the reading that follows the telling says no such first session"
    );
}
