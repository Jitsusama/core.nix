//! What moved of a ledger since it was last written whole, kept as
//! lines: what a keep writes, what a read takes of a whole and of
//! the file of lines a build from before the node's journal left
//! beside it, and where the ledger is written whole again.

use std::path::PathBuf;

use super::*;
use crate::share::tree::content;
use crate::stand_in::ledgers::on_disk;

mod journalled;
mod journey_left;
mod looked_heard;
mod older_whole;
mod passed_kept;
mod read_unopened;
mod said_as_files;
mod shared_parts;

const QUEST: &str = "QEST-20261216-SINCE1";

/// A file of the quest's record.
const NOTES: &str = "record/attachments/notes.md";

/// Where the ledger's whole stands under `dir`.
fn whole_at(dir: &Path) -> PathBuf {
    dir.join("shared").join(format!("{QUEST}.json"))
}

/// Where the file of lines a build from before the node's journal
/// kept beside the ledger stands under `dir`.
fn lines_at(dir: &Path) -> PathBuf {
    dir.join("shared").join(format!("{QUEST}.since"))
}

/// Where the node's journal stands under `dir`.
fn journal_at(dir: &Path) -> PathBuf {
    dir.join("shared").join("ledgers.since")
}

/// Where the one file of lines passed over that the quest keeps
/// stands under `dir`.
fn aside_at(dir: &Path) -> PathBuf {
    dir.join("shared").join(format!("{QUEST}.passed"))
}

/// A file held with `text`.
fn holding(text: &str) -> Entry {
    Entry {
        hash: Some(content(text.as_bytes()).hash),
        ..Entry::default()
    }
}

/// Holds the quest's ledger, has `change` change it, and keeps it.
fn kept(ledgers: &Ledgers, change: impl FnOnce(&mut Ledger)) {
    let mut held = ledgers.hold(QUEST).expect("held");
    change(&mut held.ledger);
    held.keep().expect("kept");
}

/// Keeps [`NOTES`] in the quest's ledger as holding `text`.
fn kept_notes(ledgers: &Ledgers, text: &str) {
    kept(ledgers, |ledger| {
        ledger.files.insert(NOTES.to_owned(), holding(text));
    });
}

/// A map holding one key under every tag, at `tag`'s own value, and
/// one key of `tag`'s own.
fn keyed<V>(tag: &str, held: impl Fn(&str) -> V) -> BTreeMap<String, V> {
    let both = ("both".to_owned(), held(tag));
    BTreeMap::from([both, (format!("of-{tag}"), held("own"))])
}

/// A map by machine: tern under every tag, and under `tag` alone a
/// machine holding as much and one holding nothing.
fn by_machine<V>(
    tag: &str,
    held: impl Fn(&str) -> V + Copy,
) -> BTreeMap<String, BTreeMap<String, V>> {
    BTreeMap::from([
        ("tern".to_owned(), keyed(tag, held)),
        (format!("wren-{tag}"), keyed(tag, held)),
        (format!("gull-{tag}"), BTreeMap::new()),
    ])
}

/// A ledger whose every map holds something under `tag` that it
/// holds under no other, and something it holds otherwise, all of it
/// changed by one machine and held by tern, so no machine is first
/// named between two of them. Each part of a ledger is named, so one
/// added to it is given a value here before this builds.
fn every_map(tag: &str) -> Ledger {
    let version = |held: &str| {
        let once = Version::default().changed_on("skiff");
        if held == "second" {
            once.changed_on("skiff")
        } else {
            once
        }
    };
    let state = |held: &str| State {
        hash: Some(held.to_owned()),
        version: version(held),
    };
    let count = |held: &str| u64::from(held.as_bytes().first().copied().unwrap_or(0));
    Ledger {
        files: keyed(tag, |held| Entry {
            hash: Some(held.to_owned()),
            version: version(held),
            seen: Some(Seen {
                len: count(held),
                modified: 9,
            }),
        })
        .into(),
        journey: journey::Journey::None,
        apart: None,
        scratch: BTreeSet::new(),
        clones: keyed(tag, |held| Clone {
            remote: held.to_owned(),
            branch: Some(format!("{held}-branch")),
        })
        .into(),
        theirs: BTreeMap::from([("tern".to_owned(), keyed(tag, state))]).into(),
        forgotten: keyed(tag, version).into(),
        away: keyed(tag, state).into(),
        readme_alone: BTreeSet::new(),
        read: by_machine(tag, state).into(),
        held_by: by_machine(tag, str::to_owned).into(),
        cut_by: by_machine(tag, |held| format!("cut-{held}")).into(),
        sent: by_machine(tag, |held| vec![held.to_owned(), "older".to_owned()]).into(),
        written: by_machine(tag, count).into(),
        above: false,
        aside: false,
        waits_for: None,
        ended_by: None,
        ends_for: None,
        landed: keyed(tag, |held| Landed {
            hash: held.to_owned(),
            named: vec![held.len()],
        })
        .into(),
        weighed: keyed(tag, count).into(),
        by_workers: keyed(tag, count).into(),
        bound: bound::Bound::default(),
    }
}

#[test]
fn what_a_keep_wrote_is_read_by_a_process_that_never_read_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let ledgers = Ledgers::in_state(dir.path());
    kept_notes(&ledgers, "one");
    kept_notes(&ledgers, "two");
    assert_eq!(
        on_disk(dir.path(), QUEST).files.get(NOTES),
        Some(&holding("two")),
        "the second keep's change is read from the disk"
    );
}

#[test]
fn a_change_of_the_shared_folders_stands_in_the_whole() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let ledgers = Ledgers::in_state(dir.path());
    kept_notes(&ledgers, "one");
    kept_notes(&ledgers, "two");
    kept(&ledgers, |ledger| {
        ledger.scratch.insert("handover".to_owned());
    });
    let whole = fs::read_to_string(whole_at(dir.path())).expect("the whole read");
    assert!(
        whole.contains(r#""scratch":["handover"]"#),
        "a program that reads the whole alone finds the folder shared: {whole}"
    );
}

#[test]
fn every_part_of_a_ledger_comes_back_as_it_was_kept() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let ledgers = Ledgers::in_state(dir.path());
    let (first, second) = (every_map("first"), every_map("second"));
    kept(&ledgers, |ledger| *ledger = first.clone());
    assert_eq!(on_disk(dir.path(), QUEST), first, "the first, kept whole");
    kept(&ledgers, |ledger| *ledger = second.clone());
    assert_eq!(
        on_disk(dir.path(), QUEST),
        second,
        "each map holds what the second keep left in it, and no more"
    );
    let parts: [fn(&mut Ledger); 7] = [
        |ledger| ledger.journey = Some("# Journey\n".to_owned()).into(),
        |ledger| {
            ledger.scratch.insert("handover".to_owned());
        },
        |ledger| {
            ledger.readme_alone.insert("tern".to_owned());
        },
        |ledger| ledger.above = true,
        |ledger| ledger.aside = true,
        |ledger| ledger.waits_for = Some("tern".to_owned()),
        |ledger| ledger.ended_by = Some("wren".to_owned()),
    ];
    let mut whole = second;
    for (n, part) in parts.into_iter().enumerate() {
        part(&mut whole);
        kept(&ledgers, |ledger| *ledger = whole.clone());
        assert_eq!(
            on_disk(dir.path(), QUEST),
            whole,
            "the part that is no map, {n} of the seven, holds what its keep left in it"
        );
    }
}

#[test]
fn a_machine_first_named_stands_in_the_whole() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let ledgers = Ledgers::in_state(dir.path());
    let by = |machine: &str| Entry {
        version: Version::default().changed_on(machine),
        ..holding("one")
    };
    kept(&ledgers, |ledger| {
        ledger.files.insert(NOTES.to_owned(), by("skiff"));
        let bundle = "scratch/handover/a.bundle".to_owned();
        ledger.files.insert(bundle, by("skiff"));
    });
    kept_notes(&ledgers, "two");
    // A program that reads the whole alone tells the machines that
    // hold a quest's scratch by who changed a file of it, and those
    // that hold some of a quest by who is said to.
    kept(&ledgers, |ledger| {
        let bundle = "scratch/handover/b.bundle".to_owned();
        ledger.files.insert(bundle, by("tern"));
    });
    let whole = fs::read_to_string(whole_at(dir.path())).expect("the whole read");
    assert!(
        whole.contains(r#""tern""#),
        "the whole names a machine that first changed a file of the scratch: {whole}"
    );
    kept(&ledgers, |ledger| {
        let held = BTreeMap::from([(NOTES.to_owned(), by("skiff").state())]);
        ledger.theirs.insert("wren".to_owned(), held);
    });
    let whole = fs::read_to_string(whole_at(dir.path())).expect("the whole read");
    assert!(
        whole.contains(r#""wren""#),
        "the whole names a machine first said to hold some of the quest: {whole}"
    );
}

use crate::stand_in::ledgers::copied;

/// The number `text` names where it opens with `opens`.
fn number_in<'a>(text: &'a str, opens: &str) -> Option<&'a str> {
    let rest = text.strip_prefix(opens)?;
    rest.split(|byte: char| !byte.is_ascii_digit()).next()
}

/// Lays beside the quest's whole under `dir` a file of lines that
/// follows it, as a build from before the node's journal left one,
/// its one line saying that [`NOTES`] now holds `text`.
fn left_beside(dir: &Path, text: &str) {
    let whole = fs::read_to_string(whole_at(dir)).expect("the whole read");
    let number = number_in(&whole, "{\"whole\":").expect("the whole names a number");
    fs::write(lines_at(dir), format!("{{\"follows\":{number}}}\n")).expect("the lines laid");
    line_added(dir, text);
}

/// Adds to the file of lines beside the quest's whole under `dir`,
/// as a process of such a build would, one saying that [`NOTES`]
/// now holds `text`.
fn line_added(dir: &Path, text: &str) {
    use std::io::Write as _;
    let held = serde_json::to_string(&holding(text)).expect("an entry is written as JSON");
    let line = format!("{{\"files\":{{\"{NOTES}\":{held}}}}}\n");
    let lines = fs::OpenOptions::new().append(true).open(lines_at(dir));
    let mut lines = lines.expect("the lines opened");
    lines.write_all(line.as_bytes()).expect("a line added");
}

/// Keeps the quest's ledger whole, lays a file of one line beside
/// it ([`left_beside`]), and has this process read the two, as
/// one that kept the line would have.
fn kept_with_a_line(ledgers: &Ledgers, dir: &Path) {
    kept_notes(ledgers, "one");
    left_beside(dir, "two");
    let read = ledgers.look(QUEST).expect("looked");
    assert_eq!(
        read.files.get(NOTES),
        Some(&holding("two")),
        "a line of a file beside the whole is read"
    );
}

#[test]
fn a_keep_of_one_files_change_adds_a_line_and_leaves_the_whole_as_it_stood() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let ledgers = Ledgers::in_state(dir.path());
    kept(&ledgers, |ledger| {
        for n in 0..200 {
            let key = format!("record/attachments/{n}.md");
            ledger.files.insert(key, holding("one"));
        }
    });
    let whole = fs::read_to_string(whole_at(dir.path())).expect("the whole read");
    kept_notes(&ledgers, "two");
    let after = fs::read_to_string(whole_at(dir.path())).expect("the whole read");
    assert_eq!(
        after, whole,
        "the whole is written by no change of one file"
    );
    let journal = fs::read_to_string(journal_at(dir.path())).unwrap_or_default();
    let mut lines = journal.lines().filter(|line| !line.is_empty());
    let named = number_in(&whole, "{\"whole\":");
    assert!(
        named.is_some(),
        "the whole names itself by a number: {whole}"
    );
    let line = lines.next().unwrap_or_default();
    assert_eq!(
        number_in(line, &format!("{{\"quest\":\"{QUEST}\",\"follows\":")),
        named,
        "the node's journal gains a line that names the quest and the whole it follows: {line}"
    );
    assert!(
        line.contains("\"line\":1,") && line.contains(NOTES),
        "the first to follow it, holding the file that moved: {line}"
    );
    assert!(line.len() < 1024, "and little else: {line}");
    assert_eq!(lines.next(), None, "and no line more");
}

#[test]
fn a_process_that_read_the_ledger_reads_a_line_added_since_and_no_whole() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let ledgers = Ledgers::in_state(dir.path());
    kept_with_a_line(&ledgers, dir.path());
    line_added(dir.path(), "three");
    let before = PARSED.with(std::cell::Cell::get);
    let read = ledgers.look(QUEST).expect("looked");
    assert_eq!(
        read.files.get(NOTES),
        Some(&holding("three")),
        "what another process kept as a line is read"
    );
    assert_eq!(
        PARSED.with(std::cell::Cell::get),
        before,
        "and the whole is parsed by none of it"
    );
}

/// Has a mycelium that reads no lines write the ledger whole over
/// `lines` lines, and holds what a read then takes and says: `passed`
/// of them, in the log's own words.
fn passed_and_said(lines: usize, passed: &str) {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let ledgers = Ledgers::in_state(dir.path());
    kept_with_a_line(&ledgers, dir.path());
    for n in 1..lines {
        line_added(dir.path(), &format!("more-{n}"));
    }
    // It writes the whole from the whole before, without the lines.
    let mut older = Ledger::default();
    older.files.insert(NOTES.to_owned(), holding("one"));
    let staged = dir.path().join("staged.json");
    let text = serde_json::to_vec(&older).expect("a ledger is written as JSON");
    fs::write(&staged, text).expect("written");
    fs::rename(staged, whole_at(dir.path())).expect("moved into place");
    for _ in 0..2 {
        let read = ledgers.look(QUEST).expect("looked");
        assert_eq!(*read, older, "the ledger is the whole that stands");
        // What is kept as read of it is let go, so the next look reads
        // the whole and its lines again.
        read_before().remove(&whole_at(dir.path()));
    }
    assert_eq!(
        crate::lines::said_holding(QUEST),
        [format!(
            "{QUEST}: a mycelium older than the one that keeps a ledger's changes in lines \
             beside it wrote this ledger whole, so {passed} lost on this machine"
        )],
        "the log says so once a whole"
    );
    kept_notes(&ledgers, "three");
    assert!(
        !lines_at(dir.path()).exists(),
        "the next keep takes the passed lines away"
    );
    let whole = fs::read_to_string(whole_at(dir.path())).expect("the whole read");
    assert!(
        number_in(&whole, "{\"whole\":").is_some(),
        "and writes the whole under a number: {whole}"
    );
    assert_eq!(
        on_disk(dir.path(), QUEST).files.get(NOTES),
        Some(&holding("three")),
        "holding what it kept"
    );
}

#[test]
fn lines_after_a_whole_that_names_no_number_are_passed_over_and_said_once() {
    passed_and_said(
        3,
        "the 3 lines kept since the whole before it are passed over and what they held is",
    );
}

#[test]
fn one_line_after_a_whole_that_names_no_number_is_said_as_one() {
    passed_and_said(
        1,
        "the 1 line kept since the whole before it is passed over and what it held is",
    );
}

#[test]
fn a_last_line_cut_short_is_passed_over_and_the_next_keep_writes_the_whole() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let ledgers = Ledgers::in_state(dir.path());
    kept_with_a_line(&ledgers, dir.path());
    line_added(dir.path(), "late");
    // The machine stops as the second line is written.
    let lines = fs::OpenOptions::new()
        .write(true)
        .open(lines_at(dir.path()));
    let lines = lines.expect("the lines opened");
    let len = lines.metadata().expect("their length").len();
    lines.set_len(len - 3).expect("cut short");
    drop(lines);
    let other = copied(dir.path());
    let ledgers = Ledgers::in_state(other.path());
    let read = ledgers.look(QUEST).expect("looked");
    assert_eq!(
        read.files.get(NOTES),
        Some(&holding("two")),
        "the whole line before it is read, and the line cut short passed over"
    );
    kept(&ledgers, |ledger| {
        ledger
            .files
            .insert("record/PLAN.md".to_owned(), holding("new"));
    });
    assert!(
        !lines_at(other.path()).exists(),
        "the next keep adds to no file that ends short of a line's end"
    );
    assert!(
        !aside_at(other.path()).exists(),
        "and keeps no file of a line that was never whole"
    );
    kept(&ledgers, |ledger| {
        ledger.files.insert(NOTES.to_owned(), holding("three"));
    });
    let anew = on_disk(other.path(), QUEST);
    assert_eq!(
        (anew.files.get(NOTES), anew.files.get("record/PLAN.md")),
        (Some(&holding("three")), Some(&holding("new"))),
        "the two holding what was read and what each keep left"
    );
}

#[test]
fn lines_past_the_wholes_own_size_are_written_into_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let ledgers = Ledgers::in_state(dir.path());
    kept_notes(&ledgers, "one");
    kept_notes(&ledgers, "two");
    kept(&ledgers, |ledger| {
        for n in 0..2_000 {
            let key = format!("record/attachments/{n}.md");
            ledger.files.insert(key, holding("one"));
        }
    });
    let whole = fs::read_to_string(whole_at(dir.path())).expect("the whole read");
    assert!(
        whole.contains("record/attachments/1999.md"),
        "a change larger than the whole, and than 64 KiB, is kept as no line"
    );
    let anew = on_disk(dir.path(), QUEST);
    assert_eq!(
        (anew.files.len(), anew.files.get(NOTES)),
        (2_001, Some(&holding("two"))),
        "the whole holds it, and what the line before it held"
    );
}

// A byte of line draws a byte of whole after it and no more: at
// half the whole it drew two, and five workers' takes of a hypha of
// 8,400 files wrote 22.6 MB where 14.3 MB holds the same.
#[test]
fn lines_up_to_the_wholes_own_size_stay_lines() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let ledgers = Ledgers::in_state(dir.path());
    let keys: Vec<String> = (0..4_000)
        .map(|n| format!("record/attachments/{n}.md"))
        .collect();
    kept(&ledgers, |ledger| {
        for key in &keys {
            ledger.files.insert(key.clone(), holding("one"));
        }
    });
    let length = |path: PathBuf| fs::metadata(path).map_or(0, |found| found.len());
    let (whole, named) = (
        length(whole_at(dir.path())),
        journalled::whole_named(dir.path()),
    );
    assert!(
        whole / 2 > 64 * 1024,
        "half the whole, {whole} bytes, is the larger of the two bounds"
    );
    // Kept fifty files a line until the lines pass half the whole
    // and stand well short of it.
    let (two, mut changed) = (holding("two"), 0);
    for some in keys.chunks(50) {
        if length(journal_at(dir.path())) >= whole / 10 * 6 {
            break;
        }
        kept(&ledgers, |ledger| {
            for key in some {
                ledger.files.insert(key.clone(), two.clone());
            }
        });
        changed += some.len();
    }
    let lines = length(journal_at(dir.path()));
    assert!(
        (whole / 10 * 6..whole).contains(&lines),
        "the lines, {lines} bytes, lie between half the whole's {whole} and all of them"
    );
    assert_eq!(
        journalled::whole_named(dir.path()),
        named,
        "the whole was written again before its lines reached its own size"
    );
    let anew = on_disk(dir.path(), QUEST);
    let read = anew.files.values().filter(|file| **file == two);
    assert_eq!(
        read.count(),
        changed,
        "a process that reads the ledger anew reads the whole and each line after it"
    );
}

#[test]
fn an_end_takes_the_lines_away_with_the_ledger() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let ledgers = Ledgers::in_state(dir.path());
    kept_with_a_line(&ledgers, dir.path());
    ledgers.end(QUEST).expect("ended");
    assert_eq!(
        (whole_at(dir.path()).exists(), lines_at(dir.path()).exists()),
        (false, false),
        "neither the whole nor its lines stand once the share has ended"
    );
}

#[test]
fn a_stop_takes_the_lines_away_and_its_mark_holds_what_they_held() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let ledgers = Ledgers::in_state(dir.path());
    kept_with_a_line(&ledgers, dir.path());
    ledgers.stop(QUEST).expect("stopped");
    assert!(
        !lines_at(dir.path()).exists(),
        "no lines stand once a person stopped the share"
    );
    let mark = ledgers.kept_by_stop(QUEST).expect("the mark read");
    assert_eq!(
        mark.and_then(|mark| mark.files.get(NOTES).cloned()),
        Some(holding("two")),
        "the mark holds the ledger whole, the line's change in it"
    );
}

#[test]
fn a_change_kept_soon_is_written_as_a_line() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let ledgers = Ledgers::in_state(dir.path());
    unwritten_for_here(Duration::from_secs(3600));
    kept_notes(&ledgers, "one");
    let whole = fs::read_to_string(whole_at(dir.path())).expect("the whole read");
    let mut held = ledgers.hold(QUEST).expect("held");
    held.ledger.files.insert(NOTES.to_owned(), holding("two"));
    let again = |ledger: &mut Ledger| {
        ledger.files.insert(NOTES.to_owned(), holding("two"));
    };
    held.keep_soon(again).expect("kept soon");
    drop(held);
    ledgers.write_unwritten();
    let after = fs::read_to_string(whole_at(dir.path())).expect("the whole read");
    assert_eq!(after, whole, "what was held back is written as no whole");
    assert_eq!(
        on_disk(dir.path(), QUEST).files.get(NOTES),
        Some(&holding("two")),
        "and is on the disk all the same"
    );
}

#[test]
fn a_change_held_back_is_made_again_over_a_line_another_process_added() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let ledgers = Ledgers::in_state(dir.path());
    unwritten_for_here(Duration::from_secs(3600));
    kept_with_a_line(&ledgers, dir.path());
    let readme = "record/README.md";
    let mut held = ledgers.hold(QUEST).expect("held");
    held.ledger.files.insert(readme.to_owned(), holding("ours"));
    let again = move |ledger: &mut Ledger| {
        ledger.files.insert(readme.to_owned(), holding("ours"));
    };
    held.keep_soon(again).expect("kept soon");
    drop(held);
    line_added(dir.path(), "theirs");
    drop(ledgers.hold(QUEST).expect("held again"));
    let anew = on_disk(dir.path(), QUEST);
    assert_eq!(
        (anew.files.get(NOTES), anew.files.get(readme)),
        (Some(&holding("theirs")), Some(&holding("ours"))),
        "the disk holds the other's line and the change held back"
    );
}

// Each mycelium adds to the lines under the quest's lock, so only a
// hand outside one adds to them between a hold's read and its keep.
#[test]
fn a_keep_over_lines_that_grew_since_its_hold_read_them_writes_the_whole() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let ledgers = Ledgers::in_state(dir.path());
    kept_with_a_line(&ledgers, dir.path());
    let readme = "record/README.md";
    let mut held = ledgers.hold(QUEST).expect("held");
    line_added(dir.path(), "theirs");
    held.ledger.files.insert(readme.to_owned(), holding("ours"));
    held.keep().expect("kept");
    drop(held);
    assert!(
        !lines_at(dir.path()).exists(),
        "the keep adds to no lines but those its hold read, and takes them away"
    );
    let anew = on_disk(dir.path(), QUEST);
    assert_eq!(
        (anew.files.get(NOTES), anew.files.get(readme)),
        (Some(&holding("two")), Some(&holding("ours"))),
        "the whole it writes holds the ledger as it was held and kept"
    );
}

#[test]
fn each_whole_names_itself_by_a_number_no_whole_before_it_had() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let ledgers = Ledgers::in_state(dir.path());
    kept_notes(&ledgers, "one");
    let first = fs::read_to_string(whole_at(dir.path())).expect("the whole read");
    kept(&ledgers, |ledger| {
        ledger.scratch.insert("handover".to_owned());
    });
    let second = fs::read_to_string(whole_at(dir.path())).expect("the whole read");
    let (one, two) = (
        number_in(&first, "{\"whole\":"),
        number_in(&second, "{\"whole\":"),
    );
    assert!(one.is_some(), "the first whole names a number: {first}");
    assert!(two.is_some(), "the second whole names a number: {second}");
    assert_ne!(one, two, "and no two wholes the same");
}

#[test]
fn lines_after_another_numbered_whole_are_passed_over_and_said_by_none() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let ledgers = Ledgers::in_state(dir.path());
    kept_with_a_line(&ledgers, dir.path());
    // The machine stopped between a whole's write and the going of
    // the lines before it: the whole holds what they held.
    let mut newer = Ledger::default();
    newer.files.insert(NOTES.to_owned(), holding("three"));
    let held = serde_json::to_string(&newer).expect("a ledger is written as JSON");
    let staged = dir.path().join("staged.json");
    fs::write(&staged, held.replacen('{', "{\"whole\":1,", 1)).expect("written");
    fs::rename(staged, whole_at(dir.path())).expect("moved into place");
    let read = ledgers.look(QUEST).expect("looked");
    assert_eq!(*read, newer, "the ledger is the whole that stands");
    assert_eq!(
        crate::lines::said_holding(QUEST),
        Vec::<String>::new(),
        "nothing was lost, so the log says nothing"
    );
    kept_notes(&ledgers, "four");
    assert!(
        !lines_at(dir.path()).exists(),
        "the next keep adds to no lines that follow another whole"
    );
    assert_eq!(
        on_disk(dir.path(), QUEST).files.get(NOTES),
        Some(&holding("four")),
        "and the whole it writes holds what it kept"
    );
}
