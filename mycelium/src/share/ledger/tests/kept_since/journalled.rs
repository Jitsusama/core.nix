//! A node's journal of what moved of its ledgers, as a build that
//! writes none reads one: which of its lines a read lays, in which
//! order, which it passes over, and what a keep makes of a ledger
//! with a line there.

use super::*;

/// Another quest, whose lines the journal holds too.
const OTHER: &str = "QEST-20261216-OTHER1";

/// The quest's README, as a ledger names its files.
const README: &str = "record/README.md";

/// Where the node's journal stands under `dir`.
fn journal_at(dir: &Path) -> PathBuf {
    dir.join("shared").join("ledgers.since")
}

/// The number the quest's whole under `dir` names itself by.
fn whole_named(dir: &Path) -> String {
    let whole = fs::read_to_string(whole_at(dir)).expect("the whole read");
    let named = number_in(&whole, "{\"whole\":").map(str::to_owned);
    named.expect("the whole names itself by a number")
}

/// A line of the journal as a build that keeps one writes it: of
/// `quest`, following the whole numbered `follows`, the `count`th
/// to follow it, saying `moved` moved.
fn line_saying(quest: &str, follows: &str, count: u64, moved: &str) -> String {
    format!(
        "\n{{\"quest\":\"{quest}\",\"follows\":{follows},\"line\":{count},\"moved\":{moved}}}\n"
    )
}

/// A line of the journal that says [`NOTES`] now holds `text`
/// ([`line_saying`]).
fn line_of(quest: &str, follows: &str, count: u64, text: &str) -> String {
    let held = serde_json::to_string(&holding(text)).expect("an entry is written as JSON");
    let moved = format!("{{\"files\":{{\"{NOTES}\":{held}}}}}");
    line_saying(quest, follows, count, &moved)
}

/// Adds `text` to the journal under `dir`, as another process would.
fn journalled(dir: &Path, text: &str) {
    use std::io::Write as _;
    let journal = fs::OpenOptions::new()
        .append(true)
        .create(true)
        .open(journal_at(dir));
    let mut journal = journal.expect("the journal opened");
    journal.write_all(text.as_bytes()).expect("added to it");
}

/// Adds to the journal under `dir` the quest's `count`th line after
/// the whole that stands there, saying [`NOTES`] now holds `text`.
fn line_journalled(dir: &Path, count: u64, text: &str) {
    journalled(dir, &line_of(QUEST, &whole_named(dir), count, text));
}

/// What a look at the quest's ledger finds [`NOTES`] to hold.
fn notes_looked(ledgers: &Ledgers) -> Option<Entry> {
    let read = ledgers.look(QUEST).ok();
    read.and_then(|read| read.files.get(NOTES).cloned())
}

/// A folder of state whose quest's ledger was kept whole, holding
/// [`NOTES`] as `one`, and its ledgers.
fn kept_whole() -> (tempfile::TempDir, Ledgers) {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let ledgers = Ledgers::in_state(dir.path());
    kept_notes(&ledgers, "one");
    (dir, ledgers)
}

/// What the log is told as a keep writes whole a ledger some of
/// whose lines in the journal under `dir` were passed over.
fn said_passed(dir: &Path) -> String {
    format!(
        "{QUEST}: a line the node's journal keeps of this ledger's changes doesn't read, or \
         the line before it is missing, so it and each line after it are passed over; the \
         ledger is written whole again, and they stand in {}",
        journal_at(dir).display()
    )
}

#[test]
fn lines_the_journal_keeps_of_a_ledger_are_read_by_a_process_that_never_read_it() {
    let (dir, _ledgers) = kept_whole();
    line_journalled(dir.path(), 1, "two");
    line_journalled(dir.path(), 2, "three");
    let other = copied(dir.path());
    assert_eq!(
        notes_looked(&Ledgers::in_state(other.path())),
        Some(holding("three")),
        "each line that follows the whole is made in the ledger, in the order of their counts"
    );
}

#[test]
fn a_process_that_read_the_ledger_reads_a_line_the_journal_gained_and_no_whole() {
    let (dir, ledgers) = kept_whole();
    line_journalled(dir.path(), 1, "two");
    assert_eq!(
        notes_looked(&ledgers),
        Some(holding("two")),
        "a line the journal holds of a ledger this process kept is read"
    );
    line_journalled(dir.path(), 2, "three");
    let before = PARSED.with(std::cell::Cell::get);
    assert_eq!(
        notes_looked(&ledgers),
        Some(holding("three")),
        "and so is one it gained since"
    );
    assert_eq!(
        PARSED.with(std::cell::Cell::get),
        before,
        "with the whole parsed by none of it"
    );
}

#[test]
fn the_journals_lines_of_another_quest_or_another_whole_are_passed_over() {
    let (dir, ledgers) = kept_whole();
    let follows = whole_named(dir.path());
    journalled(dir.path(), "{\"turned\":7}\n");
    journalled(dir.path(), &line_of(OTHER, &follows, 1, "theirs"));
    journalled(dir.path(), &line_of(QUEST, "7", 1, "stale"));
    line_journalled(dir.path(), 1, "two");
    journalled(dir.path(), &line_of(OTHER, &follows, 2, "theirs again"));
    journalled(dir.path(), &line_of(QUEST, "7", 2, "staler"));
    assert_eq!(
        notes_looked(&ledgers),
        Some(holding("two")),
        "only the line that names the quest and the whole that stands is made in the ledger"
    );
}

#[test]
fn the_journals_lines_are_passed_over_where_a_file_of_lines_stands_beside_the_ledger() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let ledgers = Ledgers::in_state(dir.path());
    kept_with_a_line(&ledgers, dir.path());
    let before = whole_named(dir.path());
    // No build keeps lines of one whole in both.
    line_journalled(dir.path(), 1, "three");
    let other = copied(dir.path());
    assert_eq!(
        (
            notes_looked(&ledgers),
            notes_looked(&Ledgers::in_state(other.path()))
        ),
        (Some(holding("two")), Some(holding("two"))),
        "a process that kept the file's line, and one that never read the ledger, lay it alone"
    );
    kept(&ledgers, |ledger| {
        ledger.files.insert(README.to_owned(), holding("late"));
    });
    assert_ne!(
        whole_named(dir.path()),
        before,
        "the next keep writes the whole"
    );
    assert_eq!(
        crate::lines::said_holding(QUEST),
        [said_passed(dir.path())],
        "and tells the log of the journal's line"
    );
}

#[test]
fn a_file_of_lines_laid_beside_a_ledger_passes_over_the_journals_lines_it_was_read_with() {
    let (dir, ledgers) = kept_whole();
    line_journalled(dir.path(), 1, "two");
    assert_eq!(
        notes_looked(&ledgers),
        Some(holding("two")),
        "the journal's line is read"
    );
    let opens = format!("{{\"follows\":{}}}\n", whole_named(dir.path()));
    fs::write(lines_at(dir.path()), opens).expect("a file of lines laid");
    line_added(dir.path(), "beside");
    assert_eq!(
        notes_looked(&ledgers),
        Some(holding("beside")),
        "the ledger is read anew, from its whole and the file's line alone"
    );
}

#[test]
fn a_line_half_written_is_read_once_it_is_whole() {
    let (dir, ledgers) = kept_whole();
    let line = line_of(QUEST, &whole_named(dir.path()), 1, "two");
    let halves = line.split_at_checked(line.len() / 2);
    let (first, rest) = halves.expect("a line of one-byte letters");
    journalled(dir.path(), first);
    assert_eq!(
        notes_looked(&ledgers),
        Some(holding("one")),
        "half a line is no line yet"
    );
    journalled(dir.path(), rest);
    assert_eq!(
        notes_looked(&ledgers),
        Some(holding("two")),
        "and it is read from its start once its end is written"
    );
}

#[test]
fn a_keep_over_a_line_the_journal_gained_since_its_hold_read_it_writes_the_whole() {
    let (dir, ledgers) = kept_whole();
    let before = whole_named(dir.path());
    let mut held = ledgers.hold(QUEST).expect("held");
    line_journalled(dir.path(), 1, "theirs");
    held.ledger.files.insert(README.to_owned(), holding("ours"));
    held.keep().expect("kept");
    drop(held);
    assert_ne!(
        whole_named(dir.path()),
        before,
        "the keep adds no line after one its hold never read"
    );
    let anew = on_disk(dir.path(), QUEST);
    assert_eq!(
        (anew.files.get(NOTES), anew.files.get(README)),
        (Some(&holding("one")), Some(&holding("ours"))),
        "the whole it writes holds the ledger as it was held and kept"
    );
}

#[test]
fn a_journal_cut_shorter_than_was_read_is_read_from_its_start() {
    let (dir, ledgers) = kept_whole();
    let follows = whole_named(dir.path());
    for count in 1..=3 {
        journalled(dir.path(), &line_of(OTHER, &follows, count, "theirs"));
    }
    line_journalled(dir.path(), 1, "two");
    assert_eq!(
        notes_looked(&ledgers),
        Some(holding("two")),
        "the journal's line is read"
    );
    let cut = [
        line_of(QUEST, &follows, 1, "two"),
        line_of(QUEST, &follows, 2, "three"),
    ];
    fs::write(journal_at(dir.path()), cut.concat()).expect("written in its place, shorter");
    assert_eq!(
        notes_looked(&ledgers),
        Some(holding("three")),
        "the line it holds past those laid is read, wherever it stands there"
    );
}

#[test]
fn a_count_met_again_is_no_line() {
    let (dir, ledgers) = kept_whole();
    line_journalled(dir.path(), 1, "two");
    assert_eq!(
        notes_looked(&ledgers),
        Some(holding("two")),
        "the first line is read"
    );
    line_journalled(dir.path(), 1, "again");
    let other = copied(dir.path());
    assert_eq!(
        (
            notes_looked(&ledgers),
            notes_looked(&Ledgers::in_state(other.path()))
        ),
        (Some(holding("two")), Some(holding("two"))),
        "the first line of a count stands, to a process that laid it and to one that reads both"
    );
    line_journalled(dir.path(), 2, "three");
    let other = copied(dir.path());
    assert_eq!(
        (
            notes_looked(&ledgers),
            notes_looked(&Ledgers::in_state(other.path()))
        ),
        (Some(holding("three")), Some(holding("three"))),
        "a process that laid the first of a count, and one that reads both, lay the next count"
    );
}

#[test]
fn a_count_missing_passes_each_line_after_it_over_until_a_keep_writes_the_whole() {
    let (dir, ledgers) = kept_whole();
    let before = whole_named(dir.path());
    line_journalled(dir.path(), 1, "two");
    line_journalled(dir.path(), 3, "four");
    line_journalled(dir.path(), 4, "five");
    assert_eq!(
        notes_looked(&ledgers),
        Some(holding("two")),
        "the lines past a count that is missing are passed over"
    );
    line_journalled(dir.path(), 2, "three");
    assert_eq!(
        notes_looked(&ledgers),
        Some(holding("two")),
        "and stay so, whatever the journal gains"
    );
    assert_eq!(
        crate::lines::said_holding(QUEST),
        Vec::<String>::new(),
        "of which a read tells the log nothing"
    );
    kept(&ledgers, |ledger| {
        ledger.files.insert(README.to_owned(), holding("late"));
    });
    assert_ne!(
        whole_named(dir.path()),
        before,
        "the next keep writes the whole"
    );
    assert_eq!(
        crate::lines::said_holding(QUEST),
        [said_passed(dir.path())],
        "and tells the log once"
    );
    let anew = on_disk(dir.path(), QUEST);
    assert_eq!(
        (anew.files.get(NOTES), anew.files.get(README)),
        (Some(&holding("two")), Some(&holding("late"))),
        "the whole holding the ledger as it was read and kept"
    );
}

#[test]
fn a_journals_line_whose_moved_doesnt_read_is_passed_over_with_each_after_it() {
    let (dir, _ledgers) = kept_whole();
    let follows = whole_named(dir.path());
    line_journalled(dir.path(), 1, "two");
    journalled(
        dir.path(),
        &line_saying(QUEST, &follows, 2, "{\"files\":7}"),
    );
    line_journalled(dir.path(), 3, "four");
    let other = copied(dir.path());
    let ledgers = Ledgers::in_state(other.path());
    assert_eq!(
        notes_looked(&ledgers),
        Some(holding("two")),
        "the line before it is read, and the one after it passed over with it"
    );
    kept_notes(&ledgers, "five");
    assert_eq!(
        crate::lines::said_holding(QUEST),
        [said_passed(other.path())],
        "the keep that writes the whole tells the log"
    );
    assert_eq!(
        on_disk(other.path(), QUEST).files.get(NOTES),
        Some(&holding("five")),
        "and the whole holds what it kept"
    );
}

#[test]
fn a_keep_of_a_ledger_with_a_line_in_the_journal_writes_the_whole() {
    let (dir, ledgers) = kept_whole();
    let before = whole_named(dir.path());
    line_journalled(dir.path(), 1, "two");
    let journal = fs::read_to_string(journal_at(dir.path())).ok();
    kept(&ledgers, |ledger| {
        ledger.files.insert(README.to_owned(), holding("late"));
    });
    assert_ne!(
        whole_named(dir.path()),
        before,
        "the keep writes the whole, which the journal's line follows no longer"
    );
    let anew = on_disk(dir.path(), QUEST);
    assert_eq!(
        (anew.files.get(NOTES), anew.files.get(README)),
        (Some(&holding("two")), Some(&holding("late"))),
        "holding what the line held and what was kept"
    );
    assert_eq!(
        crate::lines::said_holding(QUEST),
        Vec::<String>::new(),
        "nothing was passed over, so the log says nothing"
    );
    kept_notes(&ledgers, "three");
    assert!(
        lines_at(dir.path()).exists(),
        "the keep after it adds a line beside the whole"
    );
    assert_eq!(
        fs::read_to_string(journal_at(dir.path())).ok(),
        journal,
        "and neither keep adds to the journal"
    );
    assert_eq!(
        on_disk(dir.path(), QUEST).files.get(NOTES),
        Some(&holding("three")),
        "the two holding what each keep left"
    );
}

// A build that reads no journal found such a file gone, and said it
// deleted to every machine.
#[test]
fn a_file_the_journal_says_is_held_no_longer_is_found_gone_by_no_scan() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let scratch = dir.path().join("scratch");
    let folders = BTreeSet::from(["notes".to_owned()]);
    let quest = quest(dir.path()).sharing(scratch.clone(), folders);
    write(&quest, "README.md", "one");
    fs::create_dir_all(scratch.join("notes")).expect("made");
    fs::write(scratch.join("notes/plan.md"), "one").expect("written");
    let ledgers = Ledgers::in_state(dir.path());
    kept(&ledgers, |ledger| {
        ledger.scan(&quest, "skiff").expect("scanned");
    });
    let key = "scratch/notes/plan.md";
    let state = on_disk(dir.path(), QUEST).files.get(key).map(Entry::state);
    let state = serde_json::to_string(&state.expect("held")).expect("a state is written as JSON");
    // The folder is taken away whole, which a build that keeps a
    // journal writes there; then it is there again, holding nothing
    // until its files come back from another machine.
    let moved = format!("{{\"files\":{{\"{key}\":null}},\"away\":{{\"{key}\":{state}}}}}");
    let follows = whole_named(dir.path());
    journalled(dir.path(), &line_saying(QUEST, &follows, 1, &moved));
    fs::remove_file(scratch.join("notes/plan.md")).expect("removed");
    let mut held = ledgers.hold(QUEST).expect("held");
    let scan = held.ledger.scan_past(&quest, "skiff").expect("scanned");
    assert_eq!(
        scan.changed, [""; 0],
        "a file the journal says is held here no longer is found gone by no scan, so said \
         deleted to no machine"
    );
    assert!(
        held.ledger.away.contains_key(key),
        "and is kept as held no longer"
    );
}

/// Puts under the name of the quest's lines under `dir` a link no
/// program can open, as a build that keeps a journal may.
fn link_laid(dir: &Path) {
    let nowhere = Path::new("ledgers.since").join("lines-stand-here");
    std::os::unix::fs::symlink(nowhere, lines_at(dir)).expect("a link laid");
}

#[test]
fn a_link_under_the_lines_name_is_no_lines() {
    let (dir, ledgers) = kept_whole();
    line_journalled(dir.path(), 1, "two");
    link_laid(dir.path());
    let other = copied_with_link(dir.path());
    assert_eq!(
        notes_looked(&Ledgers::in_state(other.path())),
        Some(holding("two")),
        "a process that never read the ledger reads its whole and the journal's line"
    );
    assert_eq!(
        notes_looked(&ledgers),
        Some(holding("two")),
        "and so does one that kept it"
    );
}

/// A folder of state holding a copy of each file the ledgers under
/// `state` stand in, and a link under the name of the quest's lines
/// where one stands there.
fn copied_with_link(state: &Path) -> tempfile::TempDir {
    let linked = fs::symlink_metadata(lines_at(state)).is_ok_and(|found| !found.is_file());
    if linked {
        fs::remove_file(lines_at(state)).expect("the link taken away");
    }
    let other = copied(state);
    if linked {
        link_laid(state);
        link_laid(other.path());
    }
    other
}

#[test]
fn a_keep_takes_away_a_link_under_the_lines_name() {
    let (dir, ledgers) = kept_whole();
    let before = whole_named(dir.path());
    link_laid(dir.path());
    assert_eq!(
        notes_looked(&ledgers),
        Some(holding("one")),
        "the ledger is read with a link under the name of its lines"
    );
    let kept = ledgers.hold(QUEST).map(|mut held| {
        held.ledger.files.insert(NOTES.to_owned(), holding("two"));
        held.keep().map_err(|error| error.to_string())
    });
    assert_eq!(
        kept.map_err(|error| error.to_string()),
        Ok(Ok(())),
        "and kept"
    );
    assert_ne!(
        whole_named(dir.path()),
        before,
        "the keep writes the whole, where it would begin lines under that name"
    );
    assert!(
        fs::symlink_metadata(lines_at(dir.path())).is_err(),
        "and takes the link away"
    );
    kept_notes(&ledgers, "three");
    assert!(
        fs::symlink_metadata(lines_at(dir.path())).is_ok_and(|found| found.is_file()),
        "the keep after it adds a line to a file beside the whole"
    );
    assert_eq!(
        on_disk(dir.path(), QUEST).files.get(NOTES),
        Some(&holding("three")),
        "the two holding what each keep left"
    );
}

#[test]
fn a_line_cut_short_in_the_journal_joins_no_line_added_after_it() {
    let (dir, _ledgers) = kept_whole();
    let follows = whole_named(dir.path());
    line_journalled(dir.path(), 1, "two");
    // The machine stops as another quest's line is written.
    let whole = line_of(OTHER, &follows, 1, "theirs");
    let cut = whole.get(..whole.len() - 9).unwrap_or_default();
    journalled(dir.path(), cut);
    line_journalled(dir.path(), 2, "three");
    let other = copied(dir.path());
    assert_eq!(
        notes_looked(&Ledgers::in_state(other.path())),
        Some(holding("three")),
        "the line added after the one cut short opens a line of its own, and is read"
    );
}

#[test]
fn a_journal_put_in_the_place_of_the_one_read_is_read_from_its_start() {
    let (dir, ledgers) = kept_whole();
    let follows = whole_named(dir.path());
    journalled(dir.path(), &line_of(OTHER, &follows, 1, "theirs"));
    line_journalled(dir.path(), 1, "two");
    assert_eq!(
        notes_looked(&ledgers),
        Some(holding("two")),
        "the journal's line is read"
    );
    // A build that keeps a journal drops the lines no whole follows
    // into a new file, and puts it in the place of the old.
    let turned = [
        line_of(QUEST, &follows, 1, "two"),
        line_of(QUEST, &follows, 2, "three"),
    ];
    let staged = dir.path().join("staged.since");
    fs::write(&staged, turned.concat()).expect("written");
    fs::rename(staged, journal_at(dir.path())).expect("moved into place");
    let before = PARSED.with(std::cell::Cell::get);
    assert_eq!(
        notes_looked(&ledgers),
        Some(holding("three")),
        "the line the new journal holds past those laid is read, wherever it stands there"
    );
    assert_eq!(
        PARSED.with(std::cell::Cell::get),
        before,
        "with the whole parsed by none of it"
    );
}
