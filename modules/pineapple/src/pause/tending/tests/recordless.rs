//! What the journal is told of an undo that no resume asked: why a
//! look took it, as a warning, ahead of the undo's own line.

use super::*;
use crate::pause::undoing::NO_RECORD;

/// What opens the line of an undo no resume asked, of `stop` as the
/// line names it, whose record is kept under the file name `kept`.
fn unasked(stop: &str, kept: &str) -> String {
    format!(
        "<4>no resume of {stop} was read: what is kept as stops/{kept}.json in \
         pineapple's state folder is gone or is no record of that stop, and a stop \
         with no record stands no longer, so what it paused is undone as after a \
         resume; a stop still wanted has to be said again: "
    )
}

/// A look whose undo of `stop` this machine took alone, leaving the
/// step `failed` where one is given, and which says of each stop in
/// `recordless` that no resume asked its undo.
fn alone(stop: &str, failed: Option<&str>, recordless: &[&str]) -> Tended {
    Tended {
        took: vec![(stop.to_owned(), vec![took("here", failed)])],
        recordless: recordless.iter().map(|&stop| stop.to_owned()).collect(),
        ..Tended::default()
    }
}

#[test]
fn an_undo_no_resume_asked_says_so_as_a_warning_and_one_a_resume_asked_is_told_plainly() {
    let mut tending = Tending::default();
    assert_eq!(
        tending.lines(&alone("stop-all-1", None, &["stop-all-1"]), 0),
        vec![format!(
            "{}resuming every session on here",
            unasked("the stop stop-all-1", "stop-all-1")
        )],
        "an undo taken whole with no record of its stop left here says first, as a \
         warning, that no resume was read and why the look undid it all the same"
    );
    assert_eq!(
        tending.lines(&alone("stop-all-2", None, &["stop-all-1"]), MINUTE),
        vec!["resuming every session on here".to_owned()],
        "the undo of a stop whose resume was read is told plainly, though the look \
         says of another stop that no resume asked its undo"
    );
}

#[test]
fn an_undo_no_resume_asked_names_its_stop_plainly_and_one_with_no_id_as_that() {
    let mut tending = Tending::default();
    assert_eq!(
        tending.lines(&alone("odd\u{1b}/1\nstop", None, &["odd\u{1b}/1\nstop"]), 0),
        vec![format!(
            "{}resuming every session on here",
            unasked("the stop odd /1 stop", "odd--1-stop")
        )],
        "a stop's id is told on one line, its escape and its line end as blanks, \
         and its file by the name its record is kept under"
    );
    assert_eq!(
        tending.lines(&alone("", None, &[""]), MINUTE),
        vec![format!(
            "{}resuming every session on here",
            unasked("a stop with no id", "")
        )],
        "and a stop whose id says nothing is called that, so no name stands empty"
    );
}

#[test]
fn an_undo_no_resume_asked_that_left_a_step_is_one_warning_rationed_as_any_is() {
    let mut tending = Tending::default();
    let left = alone(
        "stop-all-1",
        Some("couldn't thaw work-1.scope: no"),
        &["stop-all-1"],
    );
    assert_eq!(
        tending.lines(&left, 0),
        vec![rationed(
            &format!(
                "{}resuming every session on here; here couldn't thaw work-1.scope: no, \
                 tried again each minute",
                unasked("the stop stop-all-1", "stop-all-1")
            ),
            1
        )],
        "an undo no resume asked that left a step says both in one warning, marked \
         as one once"
    );
    assert_eq!(
        tending.lines(&left, MINUTE),
        Vec::<String>::new(),
        "and the minute's try that leaves the same step says nothing, as any does"
    );
}

#[test]
fn an_undo_whose_machine_is_owed_the_record_is_left_to_that_machines_words() {
    let mut tending = Tending::default();
    let owed = vec![took("here", None), took("mac", Some(NO_RECORD))];
    let look = Tended {
        took: vec![("stop-all-1".to_owned(), owed.clone())],
        recordless: vec!["stop-all-1".to_owned()],
        ..Tended::default()
    };
    let line = said("resuming", &owed, None);
    assert!(
        line.ends_with(NO_RECORD),
        "the line of such an undo says the record is gone: {line}"
    );
    assert_eq!(
        tending.lines(&look, 0),
        vec![rationed(&format!("<4>{line}"), 1)],
        "so nothing is said ahead of it, which would say the same twice"
    );
}
