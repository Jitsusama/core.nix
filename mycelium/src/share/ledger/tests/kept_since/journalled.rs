//! A node's journal of what moved of its ledgers: which of its
//! lines a read lays, in which order, which it passes over, what a
//! keep adds to it, the link a ledger's first line lays, and the
//! journal turned once it is past its bound.

use super::*;

/// Another quest, whose lines the journal holds too.
const OTHER: &str = "QEST-20261216-OTHER1";

/// The quest's README, as a ledger names its files.
const README: &str = "record/README.md";

/// The number the quest's whole under `dir` names itself by.
pub(super) fn whole_named(dir: &Path) -> String {
    let whole = fs::read_to_string(whole_at(dir)).expect("the whole read");
    let named = number_in(&whole, "{\"whole\":").map(str::to_owned);
    named.expect("the whole names itself by a number")
}

/// A line of the journal as a build that keeps one writes it: of
/// `quest`, following the whole numbered `follows`, the `count`th
/// to follow it, saying `moved` moved.
pub(super) fn line_saying(quest: &str, follows: &str, count: u64, moved: &str) -> String {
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
pub(super) fn journalled(dir: &Path, text: &str) {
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
pub(super) fn notes_looked(ledgers: &Ledgers) -> Option<Entry> {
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
         ledger is written whole again, and they are kept as {}",
        aside_at(dir).display()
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
    let passed = [(3, "four"), (4, "five"), (2, "three")]
        .map(|(count, text)| line_of(QUEST, &before, count, text).trim_start().to_owned());
    assert_eq!(
        fs::read_to_string(aside_at(dir.path())).ok(),
        Some(passed.concat()),
        "keeping them as they stood, under the quest's one name for lines passed over"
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
fn a_keep_of_a_ledger_with_a_line_in_the_journal_adds_the_next() {
    let (dir, ledgers) = kept_whole();
    let before = whole_named(dir.path());
    line_journalled(dir.path(), 1, "two");
    kept(&ledgers, |ledger| {
        ledger.files.insert(README.to_owned(), holding("late"));
    });
    assert_eq!(whole_named(dir.path()), before, "the keep writes no whole");
    let journal = fs::read_to_string(journal_at(dir.path())).unwrap_or_default();
    let last = journal.lines().rfind(|line| !line.is_empty());
    let last = last.unwrap_or_default();
    assert!(
        last.contains("\"line\":2,") && last.contains(README),
        "and adds the second line to follow it, holding what it kept: {last}"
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

/// Where the link under the name of a ledger's file of lines
/// points.
fn nowhere() -> PathBuf {
    Path::new("ledgers.since").join("lines-stand-here")
}

/// Puts under the name of the quest's lines under `dir` the link a
/// ledger's first line lays there.
fn link_laid(dir: &Path) {
    std::os::unix::fs::symlink(nowhere(), lines_at(dir)).expect("a link laid");
}

#[test]
fn a_link_under_the_lines_name_is_no_lines() {
    let (dir, ledgers) = kept_whole();
    line_journalled(dir.path(), 1, "two");
    link_laid(dir.path());
    let other = copied(dir.path());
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

#[test]
fn a_link_stands_under_the_lines_name_from_a_ledgers_first_line_to_its_next_whole() {
    let (dir, ledgers) = kept_whole();
    kept_notes(&ledgers, "two");
    assert_eq!(
        fs::read_link(lines_at(dir.path())).ok(),
        Some(nowhere()),
        "the keep that adds a ledger's first line lays the link"
    );
    let opened = fs::read(lines_at(dir.path())).map_err(|error| error.kind());
    assert_eq!(
        opened,
        Err(io::ErrorKind::NotADirectory),
        "which a build that reads no journal fails to open, and is not told nothing is there"
    );
    kept_notes(&ledgers, "three");
    kept(&ledgers, |ledger| {
        ledger.scratch.insert("handover".to_owned());
    });
    assert!(
        fs::symlink_metadata(lines_at(dir.path())).is_err(),
        "the whole written next takes it away"
    );
    kept_notes(&ledgers, "four");
    assert_eq!(
        fs::read_link(lines_at(dir.path())).ok(),
        Some(nowhere()),
        "the first line to follow that whole lays it again"
    );
    assert_eq!(
        on_disk(dir.path(), QUEST).files.get(NOTES),
        Some(&holding("four")),
        "and the ledger reads as each keep left it"
    );
    ledgers.end(QUEST).expect("ended");
    assert!(
        fs::symlink_metadata(lines_at(dir.path())).is_err(),
        "an end takes the link away with the ledger"
    );
}

#[test]
fn the_lines_of_two_quests_stand_in_the_one_journal() {
    let (dir, ledgers) = kept_whole();
    kept_notes(&ledgers, "two");
    for text in ["theirs", "theirs again"] {
        let mut held = ledgers.hold(OTHER).expect("held");
        held.ledger.files.insert(NOTES.to_owned(), holding(text));
        held.keep().expect("kept");
    }
    let journal = fs::read_to_string(journal_at(dir.path())).unwrap_or_default();
    let named = |quest: &str| {
        let lines = journal.lines().filter(|line| line.contains(quest));
        lines.count()
    };
    assert_eq!(
        (named(QUEST), named(OTHER)),
        (1, 1),
        "each quest's keep adds its line to the node's one journal: {journal}"
    );
    let read = |quest: &str| on_disk(dir.path(), quest).files.get(NOTES).cloned();
    assert_eq!(
        (read(QUEST), read(OTHER)),
        (Some(holding("two")), Some(holding("theirs again"))),
        "and a read of each lays its own"
    );
}

#[test]
fn a_keep_of_a_ledger_with_a_file_of_lines_beside_it_writes_the_whole() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let ledgers = Ledgers::in_state(dir.path());
    kept_with_a_line(&ledgers, dir.path());
    let before = whole_named(dir.path());
    kept(&ledgers, |ledger| {
        ledger.files.insert(README.to_owned(), holding("late"));
    });
    assert_ne!(
        whole_named(dir.path()),
        before,
        "a keep adds no line to a file a build from before the journal left"
    );
    assert!(
        fs::symlink_metadata(lines_at(dir.path())).is_err(),
        "and the whole it writes takes the file away"
    );
    let anew = on_disk(dir.path(), QUEST);
    assert_eq!(
        (anew.files.get(NOTES), anew.files.get(README)),
        (Some(&holding("two")), Some(&holding("late"))),
        "holding what the file's line held and what was kept"
    );
}

#[test]
fn a_keep_adds_its_line_whole_after_one_cut_short() {
    let (dir, ledgers) = kept_whole();
    let whole = line_of(OTHER, &whole_named(dir.path()), 1, "theirs");
    // The machine stopped as another quest's line was written.
    journalled(dir.path(), whole.get(..whole.len() - 9).unwrap_or_default());
    kept_notes(&ledgers, "two");
    let journal = fs::read_to_string(journal_at(dir.path())).unwrap_or_default();
    let last = journal.lines().next_back().unwrap_or_default();
    assert!(
        last.starts_with(&format!("{{\"quest\":\"{QUEST}\"")),
        "the line a keep adds opens a line of its own: {last}"
    );
    assert_eq!(
        on_disk(dir.path(), QUEST).files.get(NOTES),
        Some(&holding("two")),
        "and is read"
    );
}

/// The bytes the journal under `dir` holds.
fn journal_len(dir: &Path) -> u64 {
    fs::metadata(journal_at(dir)).map_or(0, |found| found.len())
}

#[test]
fn lines_that_together_pass_the_bound_are_written_into_the_whole() {
    let (dir, ledgers) = kept_whole();
    let before = whole_named(dir.path());
    // Each keep moves two hundred files, of a whole that holds one.
    let many = |turn: u64| {
        move |ledger: &mut Ledger| {
            for n in 0..200 {
                let key = format!("record/attachments/{turn}-{n}.md");
                ledger.files.insert(key, holding("more"));
            }
        }
    };
    kept(&ledgers, many(0));
    let line = journal_len(dir.path()).saturating_sub(2);
    assert!(line > 0, "a keep adds its line to the journal");
    let fit = 64 * 1024 / line;
    for turn in 1..fit {
        kept(&ledgers, many(turn));
    }
    let journal = fs::read_to_string(journal_at(dir.path())).unwrap_or_default();
    let lines = journal.lines().filter(|line| !line.is_empty()).count();
    assert_eq!(
        (u64::try_from(lines).ok(), whole_named(dir.path())),
        (Some(fit), before.clone()),
        "lines that together stay under 64 KiB are added to the journal"
    );
    kept(&ledgers, many(fit));
    assert_ne!(
        whole_named(dir.path()),
        before,
        "the keep whose line would take them past it writes the whole"
    );
    assert_eq!(
        u64::try_from(on_disk(dir.path(), QUEST).files.len()).ok(),
        Some(1 + 200 * (fit + 1)),
        "which holds what each keep left"
    );
}

#[test]
fn a_journal_past_its_bound_is_turned_to_the_lines_that_still_follow_a_whole() {
    let (dir, ledgers) = kept_whole();
    kept_notes(&ledgers, "two");
    // Lines of a whole written again since, and of a quest whose
    // ledger is gone, past a mebibyte of them.
    let stale = [
        line_of(QUEST, "7", 1, "stale"),
        line_of(OTHER, &whole_named(dir.path()), 1, "gone"),
    ]
    .concat();
    journalled(dir.path(), &stale.repeat(1024 * 1024 / stale.len() + 1));
    kept_notes(&ledgers, "three");
    let journal = fs::read_to_string(journal_at(dir.path())).unwrap_or_default();
    let lines: Vec<&str> = journal.lines().filter(|line| !line.is_empty()).collect();
    let first = lines.first().copied().unwrap_or_default();
    let carried = number_in(first, "{\"carried\":").and_then(|carried| carried.parse().ok());
    let after = lines.iter().skip(1);
    let counts = after.clone().map(|line| {
        let named = line.contains(QUEST) && line.contains(NOTES);
        let (one, two) = ("\"line\":1,", "\"line\":2,");
        (named, line.contains(one), line.contains(two))
    });
    assert_eq!(
        (carried, counts.collect::<Vec<_>>()),
        (
            Some(after.map(|line| line.len() + 1).sum::<usize>()),
            vec![(true, true, false), (true, false, true)]
        ),
        "the keep that takes it past its bound writes it anew: the bytes it carried over, and \
         the two lines that follow the whole that stands"
    );
    let anew = on_disk(dir.path(), QUEST).files.get(NOTES).cloned();
    assert_eq!(
        (notes_looked(&ledgers), anew),
        (Some(holding("three")), Some(holding("three"))),
        "the ledger reads as it did, to the process that turned it and to one that never read it"
    );
    kept_notes(&ledgers, "four");
    assert_eq!(
        on_disk(dir.path(), QUEST).files.get(NOTES),
        Some(&holding("four")),
        "and the keep after adds its line to the journal turned"
    );
}

#[test]
fn a_turned_journal_is_turned_again_only_past_twice_what_it_carried() {
    let (dir, ledgers) = kept_whole();
    let stale = line_of(QUEST, "7", 1, "stale");
    let filling = |bytes: usize| stale.repeat(bytes / stale.len() + 1);
    journalled(dir.path(), "{\"carried\":900000}\n");
    journalled(dir.path(), &filling(1_200_000));
    kept_notes(&ledgers, "two");
    let len = journal_len(dir.path());
    assert!(
        len > 1_200_000,
        "a journal under twice what its last turn carried is left as it stands: {len}"
    );
    journalled(dir.path(), &filling(700_000));
    kept_notes(&ledgers, "three");
    let len = journal_len(dir.path());
    assert!(len < 4096, "and past twice that it is turned: {len}");
    assert_eq!(
        on_disk(dir.path(), QUEST).files.get(NOTES),
        Some(&holding("three")),
        "the ledger reading as each keep left it"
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
