//! How a hold ended as its holder keeps it: the tests of
//! `../outcome.rs`, which share its private parts.

use super::*;

fn ended(id: &str) -> Outcome {
    Outcome {
        id: id.to_owned(),
        command: vec!["pi".to_owned()],
        since: "2026-12-01T19:00:00Z".to_owned(),
        at: "2026-12-01T19:00:01Z".to_owned(),
        code: Some(127),
        signal: None,
        tail: vec!["sh: pi: command not found".to_owned()],
        asked: false,
        typed: false,
        pid: None,
        counted: None,
    }
}

#[test]
fn a_line_ended_twice_over_is_kept() {
    // A program's "\r\n" comes off a terminal as "\r\r\n".
    assert_eq!(plain(b"first\r\r\nsecond\r\r\n"), vec!["first", "second"]);
}

#[test]
fn marks_that_reorder_a_line_are_taken_out() {
    assert_eq!(
        plain("a\u{202e}b\u{2066}c\u{200f}d".as_bytes()),
        vec!["abcd"],
        "so a line prints as it reads"
    );
}

#[test]
fn a_tail_cut_keeps_what_it_can() {
    let mut tail = Tail::default();
    tail.keep(&[b'y'; TAIL_BYTES * 2]);
    assert_eq!(
        tail.lines(),
        vec!["y".repeat(LINE_MOST)],
        "a last line longer than what is kept is still said"
    );
    let mut tail = Tail::default();
    tail.keep(b"gone\n");
    tail.keep(b"first\n");
    // Past the most by "gone\n" alone, so the cut falls on a line's end.
    tail.keep(&[b'z'; TAIL_BYTES - 6]);
    assert_eq!(
        tail.lines(),
        vec!["first".to_owned(), "z".repeat(LINE_MOST)],
        "a line whole after the cut is kept"
    );
}

#[test]
fn a_programs_output_reads_as_the_lines_a_terminal_shows() {
    let shown = b"\x1b[1;31merror:\x1b[0m no pi\r\n\x1b]0;a title\x07\
                  50%\r100%\n\n\tdone\x08\x1b(B\n";
    assert_eq!(
        plain(shown),
        vec!["error: no pi", "100%", " done"],
        "escapes, titles and controls go, a return draws the line again"
    );
    let many = (0..30)
        .map(|line| format!("line {line}"))
        .collect::<Vec<_>>()
        .join("\n");
    let lines = plain(many.as_bytes());
    assert_eq!(lines.len(), TAIL_LINES, "only the last lines are said");
    assert_eq!(lines.last().map(String::as_str), Some("line 29"));
    let long = "x".repeat(LINE_MOST * 2);
    assert_eq!(
        plain(long.as_bytes())[0].chars().count(),
        LINE_MOST,
        "a long line is cut"
    );
}

#[test]
fn a_tail_keeps_the_last_of_what_came_and_drops_a_line_cut_short() {
    let mut tail = Tail::default();
    tail.keep(b"first\n");
    tail.keep(b"second\n");
    assert_eq!(tail.lines(), vec!["first", "second"], "all of it is kept");
    let mut tail = Tail::default();
    tail.keep(&[b'y'; TAIL_BYTES]);
    tail.keep(b"\nthe end\n");
    assert_eq!(
        tail.lines(),
        vec!["the end"],
        "the line whose start was let go is left out"
    );
}

#[test]
fn an_outcome_kept_is_read_back_and_one_past_its_week_goes() {
    use std::os::unix::fs::PermissionsExt as _;
    let dir = tempfile::tempdir().expect("a temporary folder");
    write(dir.path(), &ended("old1")).expect("the old one is kept");
    let old = SystemTime::now() - KEPT_FOR - Duration::from_secs(60);
    fs::File::options()
        .write(true)
        .open(path(dir.path(), "old1"))
        .and_then(|file| file.set_modified(old))
        .expect("it is made a week old");
    write(dir.path(), &ended("new1")).expect("the new one is kept");
    assert_eq!(
        read(dir.path(), "new1").expect("it reads"),
        Some(ended("new1")),
        "read back"
    );
    assert_eq!(
        read(dir.path(), "old1").expect("it reads"),
        None,
        "one past its week goes"
    );
    let mode = fs::metadata(path(dir.path(), "new1"))
        .expect("it is there")
        .permissions()
        .mode();
    assert_eq!(mode & 0o077, 0, "only its login reads it");
    forget(dir.path(), "new1");
    assert_eq!(
        read(dir.path(), "new1").expect("it reads"),
        None,
        "forgotten"
    );
}

#[test]
fn one_that_wont_read_is_said_to_be_kept() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    fs::write(path(dir.path(), "torn1"), b"{\"id\": \"torn").expect("a torn one");
    assert!(read(dir.path(), "torn1").is_err(), "a torn one is an error");
    assert!(
        read(dir.path(), "none1").is_ok_and(|kept| kept.is_none()),
        "none kept is none"
    );
}

#[test]
fn a_part_written_one_past_its_week_goes() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let part = dir.path().join(".left1.ended.part");
    fs::write(&part, b"{").expect("a part written one");
    let old = SystemTime::now() - KEPT_FOR - Duration::from_secs(60);
    fs::File::options()
        .write(true)
        .open(&part)
        .and_then(|file| file.set_modified(old))
        .expect("it is made a week old");
    write(dir.path(), &ended("new2")).expect("a new one is kept");
    assert!(
        !part.exists(),
        "a holder killed as it wrote leaves nothing for good"
    );
}

// A node keeps who asked a hold's end beside its outcome, under
// the hold's id. It goes as the outcome does, when a hold starts
// again under that id and once past its week, so it is never read
// as the word of who asked a later hold's end, and none lies there
// for good.
#[test]
fn who_asked_an_end_goes_as_its_outcome_does() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let asker = |id: &str| dir.path().join(format!("{id}.asker"));
    let part = dir.path().join(".left3.asker.part");
    for id in ["old3", "new3", "kept3"] {
        write(dir.path(), &ended(id)).expect("its outcome is kept");
        fs::write(asker(id), b"{}").expect("who asked is kept");
    }
    fs::write(&part, b"{").expect("a part written one");
    let old = SystemTime::now() - KEPT_FOR - Duration::from_secs(60);
    for aged in [asker("old3"), part.clone()] {
        fs::File::options()
            .write(true)
            .open(aged)
            .and_then(|file| file.set_modified(old))
            .expect("it is made a week old");
    }

    forget(dir.path(), "new3");

    assert!(
        !asker("new3").exists(),
        "who asked the end of a hold started again under its id is kept"
    );
    assert!(!asker("old3").exists(), "one past its week is kept");
    assert!(!part.exists(), "one left part written is kept for good");
    assert!(
        asker("kept3").exists(),
        "who asked another hold's end, within its week, went too"
    );
}

// What a holder tried that didn't start is kept beside an outcome
// by its rules: past its week it goes, whole or part written, and
// one within its week stays.
#[test]
fn what_a_holder_tried_goes_past_its_week_as_an_outcome_does() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let tried = |id: &str| unstarted::path(dir.path(), id);
    let part = dir.path().join(".left4.unstarted.part");
    for kept in [tried("old4"), tried("kept4"), part.clone()] {
        fs::write(kept, b"{}").expect("what it tried is kept");
    }
    let old = SystemTime::now() - KEPT_FOR - Duration::from_secs(60);
    for aged in [tried("old4"), part.clone()] {
        fs::File::options()
            .write(true)
            .open(aged)
            .and_then(|file| file.set_modified(old))
            .expect("it is made a week old");
    }

    write(dir.path(), &ended("new4")).expect("a new outcome is kept");

    assert!(!tried("old4").exists(), "one past its week is kept");
    assert!(!part.exists(), "one left part written is kept for good");
    assert!(tried("kept4").exists(), "one within its week went too");
}

// The node's mark that it told what a holder tried is written after
// what it is of, so by its own age it would stand past it: it goes
// with what it is of, and one left with nothing beside it goes at
// its own week.
#[test]
fn the_nodes_mark_of_what_a_holder_tried_goes_with_it_past_its_week() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let tried = |id: &str| unstarted::path(dir.path(), id);
    let told = |id: &str| unstarted::told(dir.path(), id);
    for kept in [tried("old5"), told("old5"), tried("kept5"), told("kept5")] {
        fs::write(kept, b"{}").expect("it is kept");
    }
    fs::write(told("left5"), b"{}").expect("a mark with nothing beside it");
    let old = SystemTime::now() - KEPT_FOR - Duration::from_secs(60);
    for aged in [tried("old5"), told("left5")] {
        fs::File::options()
            .write(true)
            .open(aged)
            .and_then(|file| file.set_modified(old))
            .expect("it is made a week old");
    }

    write(dir.path(), &ended("new5")).expect("a new outcome is kept");

    assert!(!tried("old5").exists(), "one past its week is kept");
    assert!(
        !told("old5").exists(),
        "its mark, written since, outlived it"
    );
    assert!(!told("left5").exists(), "a mark past its week is kept");
    assert!(
        tried("kept5").exists() && told("kept5").exists(),
        "one within its week went, or its mark did"
    );
}

// Round council-20261202T074457221-000004: what came once a key was
// typed was kept for a week, its echo among it.
#[test]
fn a_tail_keeps_nothing_once_a_key_is_typed() {
    let mut tail = Tail::default();
    tail.keep(b"before\n");
    tail.typed();
    tail.keep(b"hunter2\n");
    // Round council-20261202T130025555-000013: what came before was
    // kept, and shown at the hold's end as its last words, though days
    // of the program's work may have followed it.
    assert!(
        tail.lines().is_empty(),
        "nothing, not even what came before it, which isn't its last: {:?}",
        tail.lines()
    );
}

// Round council-20261202T130025555-000013: an escape left open took
// every line after it, the ones saying why among them.
#[test]
fn an_escape_left_open_ends_with_its_line() {
    assert_eq!(
        plain(b"first\n\x1b]0;a title\nwhy it failed\n"),
        vec!["first", "why it failed"]
    );
    assert_eq!(
        plain(b"first\n\x1b[12\nwhy it failed\n"),
        vec!["first", "why it failed"]
    );
}

// Round council-20261202T130025555-000013: the Arabic letter mark
// reorders a line as the others taken out do.
#[test]
fn the_arabic_letter_mark_is_taken_out() {
    assert_eq!(plain("a\u{061c}b".as_bytes()), vec!["ab"]);
}

// Round council-20261202T074457221-000004: a long last line cut short
// and ending in a newline read as nothing at all.
#[test]
fn a_line_cut_short_is_kept_where_no_whole_one_follows_it() {
    let mut tail = Tail::default();
    let mut long = vec![b'y'; TAIL_BYTES + 10];
    long.push(b'\n');
    tail.keep(&long);
    assert_eq!(tail.lines(), vec!["y".repeat(LINE_MOST)]);
}

// Round council-20261202T074457221-000004: a long command made a good
// outcome read as torn.
#[test]
fn an_outcome_of_a_long_command_reads_back() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut long = ended("long1");
    // Round council-20261202T130025555-000013: past the most words
    // kept, so dropping that cap fails.
    long.command = vec!["x".repeat(40 * 1024); WORDS_MOST * 2];
    write(dir.path(), &long).expect("it is kept");
    let kept = read(dir.path(), "long1")
        .expect("it reads")
        .expect("it is there");
    assert_eq!(kept.command.len(), WORDS_MOST, "its words are cut short");
    assert!(
        kept.command
            .iter()
            .all(|word| word.chars().count() <= LINE_MOST),
        "its words are cut: {:?}",
        kept.command.iter().map(String::len).collect::<Vec<_>>()
    );
}

// Round council-20261202T074457221-000004: only the tail was cleaned,
// and the file was opened following a link and waiting on a pipe.
#[test]
fn what_is_read_is_cleaned_and_only_from_a_plain_file() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut planted = ended("plant1");
    planted.at = "2026\u{1b}]0;owned\u{7}-12-01".to_owned();
    planted.since = "a\u{202e}b".to_owned();
    planted.command = vec!["p\u{1b}[2Ji".to_owned()];
    planted.tail = vec!["t\u{7}ail".to_owned()];
    // A time that holds an escape is no time, so its count is none.
    planted.counted = Some(Counted {
        joined: 0,
        unjoined_since: Some("2026-12-09T08:00:00Z\u{1b}[2J".to_owned()),
    });
    fs::write(
        path(dir.path(), "plant1"),
        serde_json::to_vec(&planted).expect("JSON"),
    )
    .expect("one written by hand");
    let kept = read(dir.path(), "plant1")
        .expect("it reads")
        .expect("it is there");
    for said in [&kept.at, &kept.since, &kept.command[0], &kept.tail[0]] {
        assert!(said.chars().all(shows), "cleaned: {said:?}");
    }
    assert_eq!(kept.counted, None, "and what it counted is none: {kept:?}");
    std::os::unix::fs::symlink(path(dir.path(), "plant1"), path(dir.path(), "link1"))
        .expect("a link");
    assert!(read(dir.path(), "link1").is_err(), "a link is refused");
    let made = std::process::Command::new("mkfifo")
        .arg(path(dir.path(), "pipe1"))
        .status()
        .expect("mkfifo runs");
    assert!(made.success(), "a pipe is made");
    let (told, heard) = std::sync::mpsc::channel();
    let at = dir.path().to_owned();
    std::thread::spawn(move || {
        let _ = told.send(read(&at, "pipe1").is_err());
    });
    assert_eq!(
        heard.recv_timeout(Duration::from_secs(10)),
        Ok(true),
        "a pipe is refused rather than waited on"
    );
}

// Round council-20261202T074457221-000004: the last words written once
// read could land over a new hold's of the same id.
#[test]
fn last_words_land_only_over_what_they_follow() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let first = ended("again2");
    let mut last = first.clone();
    last.tail.push("and then".to_owned());
    write(dir.path(), &first).expect("the first is kept");
    rewrite(dir.path(), &first, &last).expect("the last is kept");
    assert_eq!(
        read(dir.path(), "again2").expect("it reads"),
        Some(last.clone())
    );
    let mut newer = ended("again2");
    newer.code = Some(0);
    write(dir.path(), &newer).expect("a new hold's is kept");
    rewrite(dir.path(), &last, &first).expect("nothing is kept");
    assert_eq!(
        read(dir.path(), "again2").expect("it reads"),
        Some(newer),
        "the new hold's stands"
    );
}

#[test]
fn how_it_ended_reads_after_it() {
    let mut outcome = ended("a1");
    assert_eq!(outcome.how(), "exited 127");
    outcome.code = None;
    outcome.signal = Some(9);
    assert_eq!(outcome.how(), "was killed by signal 9");
    outcome.signal = None;
    assert_eq!(outcome.how(), "ended before its program started");
    outcome.code = Some(75);
    outcome.asked = true;
    assert_eq!(
        outcome.how(),
        "was ended as asked",
        "an end asked for says nothing of the code it made"
    );
}

/// What the file kept of the hold `id` in `dir` says, key by key.
fn said(dir: &Path, id: &str) -> serde_json::Value {
    let kept = fs::read(path(dir, id)).expect("a kept end");
    serde_json::from_slice(&kept).expect("a kept end is JSON")
}

// The key is the file's alone: what reads the file as an outcome
// passes over it, so an end kept unread reads as the outcome it is.
#[test]
fn an_end_kept_unread_says_so_in_its_file_and_reads_as_the_outcome_it_is() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let first = ended("unread1");
    write_unread(dir.path(), &first).expect("the first is kept");
    assert_eq!(
        said(dir.path(), "unread1").get("unread"),
        Some(&serde_json::Value::Bool(true)),
        "the file says its last output is unread"
    );
    assert_eq!(
        read(dir.path(), "unread1").expect("it reads"),
        Some(first),
        "read as an outcome, the file is the outcome kept and nothing more"
    );
}

// A file with no key reads as whole, so the end kept again says the
// key no more even where the tail stands as it was.
#[test]
fn an_end_kept_again_says_unread_no_more_though_its_tail_stands() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let first = ended("unread2");
    write_unread(dir.path(), &first).expect("the first is kept");
    rewrite(dir.path(), &first, &first).expect("it is kept again");
    assert_eq!(
        said(dir.path(), "unread2").get("unread"),
        None,
        "the file kept again says no such key"
    );
    assert_eq!(
        read(dir.path(), "unread2").expect("it reads"),
        Some(first),
        "the outcome stands as it was kept"
    );
}

// A hold started again as the id keeps its own end, unread until its
// own holder has read its last output: the older holder's second
// write leaves that file as it lay, key and all.
#[test]
fn an_end_kept_again_leaves_another_holds_unread_file_as_it_lay() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let first = ended("unread3");
    let mut newer = ended("unread3");
    newer.code = Some(0);
    write_unread(dir.path(), &newer).expect("a new hold's is kept");
    rewrite(dir.path(), &first, &first).expect("nothing is kept");
    assert_eq!(
        said(dir.path(), "unread3").get("unread"),
        Some(&serde_json::Value::Bool(true)),
        "the new hold's file still says its last output is unread"
    );
    assert_eq!(
        read(dir.path(), "unread3").expect("it reads"),
        Some(newer),
        "the new hold's outcome stands"
    );
}

// An end asked for the cell that led a starter that has ended is
// read and refused, and no node ends a hold for one. The word kept
// of who asked an end named that cell all the same.
#[test]
fn no_word_is_kept_of_an_end_asked_for_the_cell_that_led_an_ended_starter() {
    use crate::hold::end::{Asker, Orphaned, Tree};
    let led = Asker::Orphaned(Orphaned {
        starter: "KESTRL".to_owned(),
        ender: "OSPHT4".to_owned(),
        hypha: "QEST-20261120-KESTRL".to_owned(),
        tree: Tree::Pushed,
    });
    assert_eq!(
        asked_by::word(&led, false),
        None,
        "no hold ends for such an asker, so none is kept as having asked"
    );
    assert_eq!(
        asked_by::word(&Asker::Starter("kestrl".to_owned()), false),
        Some("KESTRL".to_owned()),
        "a starter's own end is kept by its address, as it was"
    );
}
