//! A whole that a mycelium from before the lines wrote, under no
//! number, where the node's journal holds lines of its hypha: the
//! lines are joined to it, so no count this machine held of a file
//! falls, and what a scan and the next keep then make of it.

use super::journalled::{journalled, line_saying, notes_looked as notes, whole_named};
use super::*;

/// Another file of the hypha's record.
const PLAN: &str = "record/PLAN.md";

/// Another hypha, whose ledger is kept beside this one's.
const BESIDE: &str = "QEST-20261216-OLDER1";

/// A hypha whose ledger is gone.
const GONE: &str = "QEST-20261216-OLDER2";

/// A file held with `text`, changed `count` times by this machine.
fn at(text: &str, count: u64) -> Entry {
    Entry {
        version: Version::default().changed_past("skiff", count.saturating_sub(1)),
        ..holding(text)
    }
}

/// `held`, as a line or a whole writes it.
fn written<V: Serialize>(held: &V) -> String {
    serde_json::to_string(held).expect("written as JSON")
}

/// Adds to the journal under `dir` the hypha's `count`th line after
/// the whole that stands there, saying `moved` moved.
fn line_moving(dir: &Path, count: u64, moved: &str) {
    journalled(dir, &line_saying(QUEST, &whole_named(dir), count, moved));
}

/// What a line holds that says [`NOTES`] is now held as `entry`.
fn notes_as(entry: &Entry) -> String {
    format!("{{\"files\":{{\"{NOTES}\":{}}}}}", written(entry))
}

/// Has a mycelium that reads no lines write the hypha's ledger
/// under `dir` whole as `older`: under no number, laid out as such
/// a build writes one.
fn written_by_an_older(dir: &Path, older: &Ledger) {
    let staged = dir.join("staged.json");
    let text = serde_json::to_vec_pretty(older).expect("a ledger is written as JSON");
    fs::write(&staged, text).expect("written");
    fs::rename(staged, whole_at(dir)).expect("moved into place");
}

/// A ledger that holds [`NOTES`] as `entry` and nothing more.
fn of_notes(entry: Entry) -> Ledger {
    let mut ledger = Ledger::default();
    ledger.files.insert(NOTES.to_owned(), entry);
    ledger
}

/// A folder of state whose hypha's ledger was kept whole holding
/// [`NOTES`] as `whole`, with one line after it in the journal that
/// says `moved` moved, and its ledgers.
fn kept_with_a_line_moving(whole: Entry, moved: &str) -> (tempfile::TempDir, Ledgers) {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let ledgers = Ledgers::in_state(dir.path());
    kept(&ledgers, |ledger| {
        ledger.files.insert(NOTES.to_owned(), whole);
    });
    line_moving(dir.path(), 1, moved);
    (dir, ledgers)
}

/// What the log is told as `joined` lines of the journal are joined
/// to a whole of the hypha that names no number.
fn said_joined(joined: &str) -> String {
    format!(
        "{QUEST}: a mycelium from before a ledger's changes were kept in the node's journal \
         wrote this ledger whole, so {joined}, and no count of a file falls on this machine"
    )
}

// A session begun before a ledger's changes were kept as lines runs
// the mycelium it began on at each share. That takes a hypha's
// ledger from the whole alone, a state hours old, counts one past
// it and writes it whole. Read as the ledger, it has the node say
// its own README at 1172 where every machine given it to read holds
// 1220: each is said to have changed the file and keeps its old
// copy, and an older text they hold at the higher count is taken
// back over a newer one here.
#[test]
fn a_whole_an_older_mycelium_wrote_takes_no_count_below_the_journals_lines() {
    let (dir, ledgers) = kept_with_a_line_moving(at("one", 2), &notes_as(&at("two", 5)));
    assert_eq!(
        notes(&ledgers),
        Some(at("two", 5)),
        "the journal's line is read after its whole"
    );
    // It read the whole alone, so its change is one past the whole's.
    written_by_an_older(dir.path(), &of_notes(at("three", 3)));
    for _ in 0..2 {
        assert_eq!(
            notes(&ledgers),
            Some(at("two", 5)),
            "the file stands at the count the journal's line held of it"
        );
        // What is kept as read of it is let go, so the next look reads
        // the whole and the journal's lines again.
        read_before().remove(&whole_at(dir.path()));
    }
    assert_eq!(
        crate::lines::said_holding(QUEST),
        [said_joined(
            "the 1 line the journal holds of it is joined to it"
        )],
        "the log says so once a whole"
    );
    let other = copied(dir.path());
    assert_eq!(
        notes(&Ledgers::in_state(other.path())),
        Some(at("two", 5)),
        "a process that never read the ledger reads it so too"
    );
    kept(&ledgers, |ledger| {
        ledger.files.insert(PLAN.to_owned(), holding("new"));
    });
    let whole = fs::read_to_string(whole_at(dir.path())).expect("the whole read");
    assert!(
        number_in(&whole, "{\"whole\":").is_some(),
        "the next keep writes the whole under a number: {whole}"
    );
    let anew = on_disk(dir.path(), QUEST);
    assert_eq!(
        (anew.files.get(NOTES), anew.files.get(PLAN)),
        (Some(&at("two", 5)), Some(&holding("new"))),
        "which holds the file at that count and what was kept"
    );
}

#[test]
fn each_line_the_journal_holds_is_joined_whatever_whole_it_follows() {
    let (dir, ledgers) = kept_with_a_line_moving(at("one", 2), &notes_as(&at("two", 5)));
    // A whole is written, which the first line follows no longer.
    kept(&ledgers, |ledger| {
        ledger.scratch.insert("handover".to_owned());
    });
    line_moving(
        dir.path(),
        1,
        &format!("{{\"files\":{{\"{PLAN}\":{}}}}}", written(&at("plan", 4))),
    );
    written_by_an_older(dir.path(), &of_notes(at("three", 3)));
    let read = ledgers.look(QUEST).expect("looked");
    assert_eq!(
        (read.files.get(NOTES), read.files.get(PLAN)),
        (Some(&at("two", 5)), Some(&at("plan", 4))),
        "a line that follows the whole before the last is joined as one that follows the last"
    );
    assert_eq!(
        crate::lines::said_holding(QUEST),
        [said_joined(
            "the 2 lines the journal holds of it are joined to it"
        )],
        "and the log says how many"
    );
}

/// Keeps [`NOTES`] in the ledger of the hypha beside as holding
/// `text`.
fn kept_beside(ledgers: &Ledgers, text: &str) {
    let mut held = ledgers.hold(BESIDE).expect("held");
    held.ledger.files.insert(NOTES.to_owned(), holding(text));
    held.keep().expect("kept");
}

// At home the journal turned twice in nine hours: a turn between
// an older mycelium's write and the next read of its ledger let
// the hypha's lines go, as they followed a whole that stood no
// longer, and nothing was left to join.
#[test]
fn a_turn_carries_over_the_lines_of_a_whole_that_names_no_number() {
    let (dir, ledgers) = kept_with_a_line_moving(at("one", 2), &notes_as(&at("two", 5)));
    kept_beside(&ledgers, "one");
    written_by_an_older(dir.path(), &of_notes(at("three", 3)));
    // Lines of a hypha whose ledger is gone, past a mebibyte of them.
    let gone = line_saying(GONE, "7", 1, &notes_as(&at("gone", 1)));
    journalled(dir.path(), &gone.repeat(1024 * 1024 / gone.len() + 1));
    // The keep that finds the journal past its bound turns it.
    kept_beside(&ledgers, "two");
    let journal = fs::read_to_string(journal_at(dir.path())).unwrap_or_default();
    assert!(
        journal.starts_with("{\"carried\":") && !journal.contains(GONE),
        "the journal is turned, and holds no line of the ledger that is gone"
    );
    assert_eq!(
        notes(&ledgers),
        Some(at("two", 5)),
        "the lines of the whole that names no number are carried over, and joined to it"
    );
    // The hypha's next keep numbers the whole, so the lines carried
    // over follow it no longer, and the turn after lets them go.
    kept(&ledgers, |ledger| {
        ledger.files.insert(PLAN.to_owned(), holding("plan"));
    });
    journalled(dir.path(), &gone.repeat(1024 * 1024 / gone.len() + 1));
    kept_beside(&ledgers, "three");
    let journal = fs::read_to_string(journal_at(dir.path())).unwrap_or_default();
    assert!(
        journal.starts_with("{\"carried\":") && !journal.contains(QUEST),
        "the turn after the keep that numbers the whole carries none of its lines"
    );
    assert_eq!(
        notes(&ledgers),
        Some(at("two", 5)),
        "which the whole holds from then on"
    );
}

#[test]
fn a_line_below_what_the_older_myceliums_whole_holds_changes_nothing() {
    let (dir, ledgers) = kept_with_a_line_moving(at("one", 2), &notes_as(&at("two", 3)));
    // A numbered whole with no line after it stood between: the
    // older mycelium read more than the journal's lines hold.
    let older = of_notes(at("four", 7));
    written_by_an_older(dir.path(), &older);
    let read = ledgers.look(QUEST).expect("looked");
    assert_eq!(*read, older, "the ledger is the whole that stands");
}

/// The hypha's ledger, held with a line and an older mycelium's
/// whole that say [`NOTES`] at one count under two texts, after a
/// scan that finds `disk` on the disk: what it holds the file as.
fn scanned_at_one_count(disk: &str) -> (Option<String>, Version) {
    let (dir, ledgers) = kept_with_a_line_moving(at("one", 2), &notes_as(&at("the line's", 3)));
    written_by_an_older(dir.path(), &of_notes(at("the whole's", 3)));
    let quest = quest(dir.path());
    write(&quest, "attachments/notes.md", disk);
    let mut held = ledgers.hold(QUEST).expect("held");
    held.ledger.scan(&quest, "skiff").expect("scanned");
    let notes = held.ledger.files.get(NOTES).expect("the file is held");
    (notes.hash.clone(), notes.version.clone())
}

#[test]
fn the_older_wholes_text_on_the_disk_is_counted_past_a_line_at_its_count() {
    assert_eq!(
        scanned_at_one_count("the whole's"),
        (holding("the whole's").hash, at("", 4).version),
        "the line's entry stands, so the scan finds the disk's text changed past it: no \
         count is left said of two texts"
    );
}

#[test]
fn a_line_at_the_older_wholes_count_stands_where_the_disk_holds_its_text() {
    assert_eq!(
        scanned_at_one_count("the line's"),
        (holding("the line's").hash, at("", 3).version),
        "the file stands as every machine the line was said to holds it"
    );
}

/// What a line holds that says [`NOTES`] is held no longer, its
/// folder taken away whole, and kept as `state`.
fn notes_away(state: &State) -> String {
    format!(
        "{{\"files\":{{\"{NOTES}\":null}},\"away\":{{\"{NOTES}\":{}}}}}",
        written(state)
    )
}

// Kept as held, a file that is on the disk no longer is found gone
// by the next scan, and said deleted to every machine.
#[test]
fn a_file_a_line_keeps_as_away_is_held_no_longer_under_an_older_whole_that_saw_no_more() {
    let away = at("one", 3).state();
    let (dir, ledgers) = kept_with_a_line_moving(at("one", 2), &notes_away(&away));
    written_by_an_older(dir.path(), &of_notes(at("one", 2)));
    let read = ledgers.look(QUEST).expect("looked");
    assert_eq!(
        (read.files.get(NOTES), read.away.get(NOTES)),
        (None, Some(&away)),
        "the file is kept as the line kept it, at a count no lower than the whole's"
    );
}

#[test]
fn a_file_a_line_says_is_held_no_longer_stays_where_the_older_whole_holds_it_newer() {
    let away = at("one", 3).state();
    let (dir, ledgers) = kept_with_a_line_moving(at("one", 2), &notes_away(&away));
    let older = of_notes(at("back", 4));
    written_by_an_older(dir.path(), &older);
    let read = ledgers.look(QUEST).expect("looked");
    assert_eq!(
        *read, older,
        "a line's word that a file went takes nothing the whole holds at a count past it"
    );
}

#[test]
fn a_file_the_older_whole_keeps_as_away_comes_back_by_no_line_it_has_seen() {
    let (dir, ledgers) = kept_with_a_line_moving(at("one", 2), &notes_as(&at("two", 3)));
    let mut older = Ledger::default();
    older.away.insert(NOTES.to_owned(), at("two", 3).state());
    written_by_an_older(dir.path(), &older);
    let read = ledgers.look(QUEST).expect("looked");
    assert_eq!(
        *read, older,
        "an entry made of it would be found gone and said deleted to every machine"
    );
}

#[test]
fn what_a_machine_is_believed_to_hold_takes_a_lines_word_only_where_it_is_the_newer() {
    let (newer, older, anew) = ("record/newer.md", "record/older.md", "record/anew.md");
    let said = |count| written(&at("theirs", count).state());
    let moved = format!(
        "{{\"theirs\":{{\"tern\":{{\"{newer}\":{},\"{older}\":{},\"{anew}\":{}}}}}}}",
        said(5),
        said(2),
        said(1)
    );
    let (dir, ledgers) = kept_with_a_line_moving(at("one", 2), &moved);
    let mut whole = of_notes(at("one", 2));
    for key in [newer, older] {
        let stood = at("stood", 3).state();
        whole.theirs.hold("tern", key.to_owned(), stood);
    }
    written_by_an_older(dir.path(), &whole);
    let read = ledgers.look(QUEST).expect("looked");
    let held = |key| read.theirs.get("tern").and_then(|tern| tern.get(key));
    assert_eq!(
        (held(newer), held(older), held(anew)),
        (
            Some(&at("theirs", 5).state()),
            Some(&at("stood", 3).state()),
            Some(&at("theirs", 1).state())
        ),
        "the line's where it has seen more, the whole's where it has, and a key the whole \
         holds none of as the line says it"
    );
}

#[test]
fn a_machine_only_the_lines_name_goes_where_a_later_line_says_it_went_whole() {
    let held = format!("{{\"{NOTES}\":{}}}", written(&at("theirs", 3).state()));
    let moved = format!("{{\"theirs\":{{\"osprey\":{held},\"tern\":{held}}}}}");
    let (dir, ledgers) = kept_with_a_line_moving(at("one", 2), &moved);
    line_moving(
        dir.path(),
        2,
        "{\"theirs\":{\"osprey\":null,\"tern\":null}}",
    );
    let mut whole = of_notes(at("one", 2));
    let stood = at("stood", 4).state();
    whole.theirs.hold("osprey", NOTES.to_owned(), stood);
    written_by_an_older(dir.path(), &whole);
    let read = ledgers.look(QUEST).expect("looked");
    assert_eq!(
        *read, whole,
        "the machine the whole names holds what it held, and the one a line named and a \
         later line let go is named no longer"
    );
}

#[test]
fn a_copy_a_line_says_was_sent_is_kept_after_those_the_older_whole_names() {
    let moved = format!("{{\"sent\":{{\"osprey\":{{\"{NOTES}\":[\"one\",\"two\"]}}}}}}");
    let (dir, ledgers) = kept_with_a_line_moving(at("one", 2), &moved);
    let mut whole = of_notes(at("one", 2));
    let stood = vec!["zero".to_owned(), "one".to_owned()];
    whole.sent.hold("osprey", NOTES.to_owned(), stood);
    written_by_an_older(dir.path(), &whole);
    let read = ledgers.look(QUEST).expect("looked");
    let sent = read.sent.get("osprey").and_then(|osprey| osprey.get(NOTES));
    assert_eq!(
        sent.map(Vec::as_slice),
        Some(["zero", "one", "two"].map(str::to_owned).as_slice()),
        "a copy that comes back late under any of them is still this machine's own"
    );
}
