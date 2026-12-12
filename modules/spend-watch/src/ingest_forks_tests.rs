//! The tests of a fork of a snapshot taken for it that the history can
//! find no twin for, and of one read under the earlier rule whose log
//! can't be opened: what waits, what waits on nothing, and what is left
//! to be settled once it can be.

use super::super::tests::{TURN, own, turn_at};
use super::super::*;
use super::{held_after, snapshot_for, with_parent};

/// Whether the log at `path`, one of this machine's own, still waits
/// once it is looked at again.
fn waits(history: &History, path: &Path) -> bool {
    let found = Found {
        path: path.to_owned(),
        ..Found::default()
    };
    scan_one(history, &found, Reading::default())
        .unwrap()
        .waiting
}

/// Writes s2's log in `project`, a fork begun at 10:30 of a snapshot
/// taken for it, holding `lines` after its header: the log's path.
fn fork_holding(project: &Path, lines: &[String]) -> PathBuf {
    let header = serde_json::json!({
        "type": "session", "id": "s2", "timestamp": "2026-10-14T10:30:00Z",
        "cwd": "/y", "parentSession": snapshot_for(project, "s2"),
    });
    std::fs::create_dir_all(project).unwrap();
    let log = project.join("2026_s2.jsonl");
    let whole = [&[header.to_string()], lines].concat().join("\n");
    std::fs::write(&log, whole + "\n").unwrap();
    log
}

// A fork taken before its source's first turn copied none, so no session
// can hold a twin of what it copied and nothing is counted twice. Once
// it holds a turn of its own, every copy its log could hold was read, so
// it waits on nothing: its session is owed no turn and no pass says a
// log waits.
#[test]
fn a_fork_that_copied_nothing_waits_on_nothing_once_it_has_gone_on() {
    let dir = tempfile::tempdir().unwrap();
    let log = fork_holding(&dir.path().join("project"), &[turn_at(31)]);
    let history = History::memory();
    assert_eq!(
        held_after(&history, dir.path(), 3),
        (1, 0.5, 0),
        "a fork that copied nothing and went on doesn't hold its one turn, a half in \
         the hours and no session owed: it waits for good on a twin it can't have"
    );
    assert!(
        !waits(&history, &log),
        "a fork that copied nothing and went on is said to wait still"
    );
}

// A fork's log holds what it copied before its own turns, and may be
// read while it is still being written. One with no turn of its own yet
// may have copies still to come, so it waits; with a copy and a turn of
// its own it waits as any fork does, until the log its snapshot was
// taken of is read.
#[test]
fn a_fork_with_no_turn_of_its_own_yet_still_waits() {
    let dir = tempfile::tempdir().unwrap();
    let log = fork_holding(&dir.path().join("project"), &[]);
    let history = History::memory();
    scan(&history, &own(dir.path()), Reading::default()).unwrap();
    assert!(
        waits(&history, &log),
        "a fork that holds no turn yet was taken as one that copied nothing"
    );
    let more = format!("{TURN}\n{}\n", turn_at(31));
    let mut file = std::fs::OpenOptions::new().append(true).open(&log).unwrap();
    std::io::Write::write_all(&mut file, more.as_bytes()).unwrap();
    drop(file);
    assert_eq!(
        held_after(&history, dir.path(), 2),
        (2, 1.0, 2),
        "a fork whose copy and own turn came after its header doesn't hold both, a \
         dollar in the hours and its session owed them: it was settled before its \
         copy was read"
    );
    with_parent(dir.path());
    assert_eq!(
        held_after(&history, dir.path(), 3),
        (2, 1.0, 0),
        "a fork that waited doesn't hold 2 turns, a dollar in the hours and no session \
         owed once the log its snapshot was taken of was read"
    );
}

// The earlier rule is asked once of a log read under it, and of its
// header. A log that can't be opened then has no header to ask, so it
// is left as it was, the rule unspent, and nothing is said of its
// copies until it can be read.
#[test]
fn a_log_that_can_t_be_opened_keeps_the_earlier_rule_unspent() {
    let dir = tempfile::tempdir().unwrap();
    let found = Found {
        path: dir.path().join("project/2026_s2.jsonl"),
        ..Found::default()
    };
    let mut carry = Carry {
        copies: Copies::Earlier,
        session: Some("s2".to_owned()),
        ..Carry::default()
    };
    let history = History::memory();
    assert_eq!(
        looked_again(&history, &found, "1", &mut carry, 9),
        Ok(false),
        "a log that can't be opened is to be read again from its start, or erred"
    );
    assert_eq!(
        (carry.copies, carry.copies_known),
        (Copies::Earlier, false),
        "a log that can't be opened spent the earlier rule, or its copies are said \
         to be known"
    );
    assert_eq!(
        history.meta("copies_counted:s2"),
        None,
        "a log that can't be opened had its session marked as counted elsewhere"
    );
}
