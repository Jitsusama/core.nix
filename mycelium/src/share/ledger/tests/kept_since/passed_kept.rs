//! A line kept of a ledger's changes that doesn't read: it and each
//! line after it are passed over, the ledger is still read and held,
//! and the next keep writes the whole and keeps the file of lines,
//! one a quest.

use super::*;

/// Adds to the quest's lines under `dir` a whole line that doesn't
/// read as what moved, and answers the lines as they then stand.
fn unread_laid(dir: &Path) -> String {
    let mut lines = fs::read_to_string(lines_at(dir)).expect("the lines read");
    lines.push_str("{\"files\":7}\n");
    fs::write(lines_at(dir), &lines).expect("a line that doesn't read laid");
    lines
}

/// A ledger kept with one line, then a line that doesn't read and
/// `after` that do behind it, as a process that never read it finds
/// it: its folder, its ledgers and its lines as they stand. A look
/// there still reads it.
fn with_a_line_unread(after: usize) -> (tempfile::TempDir, Ledgers, String) {
    let dir = tempfile::tempdir().expect("a temporary folder");
    kept_with_a_line(&Ledgers::in_state(dir.path()), dir.path());
    unread_laid(dir.path());
    for n in 0..after {
        line_added(dir.path(), &format!("after-{n}"));
    }
    let lines = fs::read_to_string(lines_at(dir.path())).expect("the lines read");
    let other = copied(dir.path());
    let ledgers = Ledgers::in_state(other.path());
    let read = ledgers.look(QUEST).map(|_| ());
    assert!(
        read.is_ok(),
        "a ledger with a line that doesn't read is still read: {read:?}"
    );
    (other, ledgers, lines)
}

/// What the log is told as `passed` of the quest's lines are passed
/// over, the file they `stood` in kept under `dir`.
fn said_aside(dir: &Path, passed: &str, stood: &str) -> String {
    format!(
        "{QUEST}: a line kept of this ledger's changes doesn't read, so {passed}; the ledger \
         is written whole again, and the file {stood} stood in is kept as {}",
        aside_at(dir).display()
    )
}

#[test]
fn a_line_that_doesnt_read_is_passed_over_with_each_after_it() {
    let (other, ledgers, lines) = with_a_line_unread(1);
    let read = ledgers.look(QUEST).expect("looked");
    assert_eq!(
        read.files.get(NOTES),
        Some(&holding("two")),
        "the line before it is read, and the one after it passed over with it"
    );
    let held = ledgers
        .hold(QUEST)
        .map(|held| held.ledger.files.get(NOTES).cloned());
    assert_eq!(
        held.ok(),
        Some(Some(holding("two"))),
        "and the ledger is held as it was read"
    );
    assert_eq!(
        crate::lines::said_holding(QUEST),
        Vec::<String>::new(),
        "of which a read tells the log nothing"
    );
    assert_eq!(
        fs::read_to_string(lines_at(other.path())).ok(),
        Some(lines),
        "and it leaves the lines as they stood"
    );
}

#[test]
fn the_next_keep_writes_the_whole_and_keeps_the_file_of_lines_passed_over() {
    let (other, ledgers, lines) = with_a_line_unread(1);
    kept(&ledgers, |ledger| {
        ledger
            .files
            .insert("record/PLAN.md".to_owned(), holding("new"));
    });
    assert_eq!(
        fs::read_to_string(aside_at(other.path())).ok(),
        Some(lines),
        "the file of lines is kept as it stood, under the quest's one name for it"
    );
    assert!(
        !lines_at(other.path()).exists(),
        "and no lines stand beside the whole just written"
    );
    let anew = on_disk(other.path(), QUEST);
    assert_eq!(
        (anew.files.get(NOTES), anew.files.get("record/PLAN.md")),
        (Some(&holding("two")), Some(&holding("new"))),
        "which holds what was read and what was kept"
    );
    let said = said_aside(
        other.path(),
        "it and the 1 after it are passed over",
        "they",
    );
    assert_eq!(
        crate::lines::said_holding(QUEST),
        [said],
        "the log is told once, with how many and where they are kept"
    );
    kept_notes(&ledgers, "three");
    assert_eq!(
        crate::lines::said_holding(QUEST).len(),
        1,
        "and no more at the keep after it"
    );
    assert!(
        fs::symlink_metadata(lines_at(other.path())).is_ok(),
        "which begins the lines anew"
    );
}

#[test]
fn one_line_that_doesnt_read_is_said_as_one() {
    let (other, ledgers, _) = with_a_line_unread(0);
    kept_notes(&ledgers, "three");
    assert_eq!(
        crate::lines::said_holding(QUEST),
        [said_aside(other.path(), "it is passed over", "it")],
        "one line passed over is said as one"
    );
}

#[test]
fn lines_whose_first_doesnt_read_are_kept_aside_whole() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    kept_with_a_line(&Ledgers::in_state(dir.path()), dir.path());
    let lines = fs::read_to_string(lines_at(dir.path())).expect("the lines read");
    let rest = lines.split_once('\n').map(|(_, rest)| rest);
    let lines = format!("{{}}\n{}", rest.expect("a first line"));
    fs::write(lines_at(dir.path()), &lines).expect("a first line that doesn't read laid");
    let other = copied(dir.path());
    let ledgers = Ledgers::in_state(other.path());
    let read = ledgers.look(QUEST).expect("looked");
    assert_eq!(
        read.files.get(NOTES),
        Some(&holding("one")),
        "no line is read where the first names no whole they follow"
    );
    kept_notes(&ledgers, "three");
    assert_eq!(
        fs::read_to_string(aside_at(other.path())).ok(),
        Some(lines),
        "no whole is known to hold them, so the file is kept"
    );
    let said = said_aside(
        other.path(),
        "it and the 1 after it are passed over",
        "they",
    );
    assert_eq!(
        crate::lines::said_holding(QUEST),
        [said],
        "and the log told of both lines"
    );
}

#[test]
fn a_process_that_read_the_ledger_passes_over_a_line_added_since_that_doesnt_read() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let ledgers = Ledgers::in_state(dir.path());
    kept_with_a_line(&ledgers, dir.path());
    let lines = unread_laid(dir.path());
    let read = ledgers
        .look(QUEST)
        .map(|read| read.files.get(NOTES).cloned());
    assert_eq!(
        read.ok(),
        Some(Some(holding("two"))),
        "the ledger is read on as it stood before the line"
    );
    kept_notes(&ledgers, "three");
    assert_eq!(
        fs::read_to_string(aside_at(dir.path())).ok(),
        Some(lines),
        "and the next keep keeps the file of lines"
    );
    assert_eq!(
        crate::lines::said_holding(QUEST),
        [said_aside(dir.path(), "it is passed over", "it")],
        "telling the log of the one line"
    );
}

#[test]
fn a_file_of_lines_passed_over_later_takes_the_place_of_the_one_kept() {
    let (other, ledgers, _) = with_a_line_unread(0);
    kept_notes(&ledgers, "three");
    left_beside(other.path(), "four");
    let later = unread_laid(other.path());
    let third = copied(other.path());
    kept_notes(&Ledgers::in_state(third.path()), "five");
    assert_eq!(
        fs::read_to_string(aside_at(third.path())).ok(),
        Some(later),
        "a quest keeps one such file, the later in the earlier's place"
    );
}

// What is kept is the file the read passed lines of over: one put in
// its place since, as a hand outside mycelium may, held none of them.
#[test]
fn lines_put_in_the_place_of_those_passed_over_are_taken_away_and_kept_by_none() {
    let (other, ledgers, _) = with_a_line_unread(0);
    let mut held = ledgers.hold(QUEST).expect("held");
    let staged = other.path().join("staged.since");
    fs::write(&staged, "{\"follows\":0}\n").expect("another file of lines written");
    fs::rename(staged, lines_at(other.path())).expect("put in the place of the one read");
    let plan = "record/PLAN.md";
    held.ledger.files.insert(plan.to_owned(), holding("new"));
    held.keep().expect("kept");
    drop(held);
    assert_eq!(
        (
            lines_at(other.path()).exists(),
            aside_at(other.path()).exists()
        ),
        (false, false),
        "no lines stand beside the whole just written, and no file is kept as passed over"
    );
    assert_eq!(
        crate::lines::said_holding(QUEST),
        Vec::<String>::new(),
        "of which the log is told nothing"
    );
    let anew = on_disk(other.path(), QUEST);
    assert_eq!(
        (anew.files.get(NOTES), anew.files.get(plan)),
        (Some(&holding("two")), Some(&holding("new"))),
        "and the whole holds what was read and what was kept"
    );
}

#[test]
fn an_end_takes_the_file_of_lines_passed_over_away_with_the_ledger() {
    let (other, ledgers, _) = with_a_line_unread(0);
    kept_notes(&ledgers, "three");
    assert!(
        aside_at(other.path()).exists(),
        "the file of lines passed over is kept"
    );
    ledgers.end(QUEST).expect("ended");
    assert!(
        !aside_at(other.path()).exists(),
        "and stands no longer once the share has ended"
    );
}
