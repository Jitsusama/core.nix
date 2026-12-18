//! A ledger whose journey and forgotten deletions stand in a file
//! beside it, which the ledger names: read with what that file holds,
//! written whole, and failing its read where the file can't be read.

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::thread::LocalKey;

use serde_json::{Map, Value, json};

use super::*;

const QUEST: &str = "QEST-20261212-KEPT01";

/// A file of the quest's handover, deleted everywhere and forgotten.
const OLD: &str = "scratch/handover/old.bundle";

/// Another, forgotten too.
const GONE: &str = "scratch/handover/gone.bundle";

/// What a case has its thread do at a point of a ledger's read: what
/// another writer does there.
type Laid = RefCell<Option<Box<dyn FnMut()>>>;

thread_local! {
    /// Done each time this thread has parsed a ledger, before it
    /// looks for the file that ledger names.
    static AS_PARSED: Laid = const { RefCell::new(None) };
    /// Done each time this thread is about to open the file a ledger
    /// names, before it reads the ledger's stamp again.
    static AS_SOUGHT: Laid = const { RefCell::new(None) };
}

/// Does what a case laid at `point`.
fn done_at(point: &'static LocalKey<Laid>) {
    point.with(|laid| {
        if let Some(act) = laid.borrow_mut().as_mut() {
            act();
        }
    });
}

/// Does what a case laid to be done as this thread parses a ledger.
pub(in crate::share::ledger) fn as_parsed() {
    done_at(&AS_PARSED);
}

/// Does what a case laid to be done as this thread seeks the file a
/// ledger names.
pub(in crate::share::ledger) fn as_sought() {
    done_at(&AS_SOUGHT);
}

/// What a case laid at a point of a read, lifted as this is dropped.
struct Lifts(&'static LocalKey<Laid>);

impl Drop for Lifts {
    fn drop(&mut self) {
        self.0.with(|laid| *laid.borrow_mut() = None);
    }
}

/// Has this thread do `act` at `point` until what it answers drops.
fn lay_at(point: &'static LocalKey<Laid>, act: impl FnMut() + 'static) -> Lifts {
    point.with(|laid| *laid.borrow_mut() = Some(Box::new(act)));
    Lifts(point)
}

/// The ledger's own file, under `dir`.
fn file_of(dir: &Path) -> PathBuf {
    dir.join("shared").join(format!("{QUEST}.json"))
}

/// The file a ledger names `file`, under `dir`.
fn apart(dir: &Path, file: u64) -> PathBuf {
    dir.join("shared").join(format!("{QUEST}.apart{file}"))
}

/// The ledgers under `dir`, the quest's kept holding its README and
/// what `change` makes of it.
fn kept_with(dir: &Path, change: impl FnOnce(&mut Ledger)) -> Ledgers {
    let ledgers = Ledgers::in_state(dir);
    let mut held = ledgers.hold(QUEST).expect("held");
    let readme = Entry {
        hash: Some("one".to_owned()),
        ..Entry::default()
    };
    held.ledger.files.insert(README.to_owned(), readme);
    change(&mut held.ledger);
    held.keep().expect("kept");
    ledgers
}

/// Lays the file of the ledger under `dir` anew as `change` makes of
/// what it held, as another process writes it: this process then
/// reads the ledger again. Each laying is longer than the last, so
/// its file is told from the last whatever inode and clock it gets.
fn lay_as(dir: &Path, change: impl FnOnce(&mut Map<String, Value>)) {
    let path = file_of(dir);
    let was = fs::read(&path).expect("the ledger's file");
    let mut ledger: Value = serde_json::from_slice(&was).expect("as JSON");
    change(ledger.as_object_mut().expect("an object"));
    let mut text = serde_json::to_vec(&ledger).expect("as JSON");
    text.resize(text.len().max(was.len() + 1), b' ');
    let staged = path.with_extension("json.theirs");
    fs::write(&staged, text).expect("written");
    fs::rename(staged, &path).expect("put in its place");
}

/// Lays the ledger under `dir` anew, holding what it held.
fn lay_anew(dir: &Path) {
    lay_as(dir, |_| {});
}

/// Lays `parts` beside the ledger under `dir` as the file it names
/// `file`, then the ledger anew naming it and holding neither part,
/// as a build that keeps them apart writes the two.
fn lay_apart(dir: &Path, file: u64, parts: &[u8]) {
    fs::write(apart(dir, file), parts).expect("laid beside the ledger");
    lay_as(dir, |ledger| {
        ledger.remove("journey");
        ledger.remove("forgotten");
        ledger.insert("apart".to_owned(), json!(file));
    });
}

/// A journey and the deletions of `forgotten`, as they stand apart.
fn parts(journey: &str, forgotten: &[(&str, &Version)]) -> Vec<u8> {
    let forgotten: BTreeMap<&str, &Version> = forgotten.iter().copied().collect();
    serde_json::to_vec(&json!({"journey": journey, "forgotten": forgotten})).expect("as JSON")
}

/// A ledger whose parts stand in the file it names 1: a journey, and
/// the deletion of [`OLD`] at the version given back.
fn named_one() -> (tempfile::TempDir, Ledgers, Version) {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let ledgers = kept_with(dir.path(), |_| {});
    let deleted = Version::default().changed_on("tern");
    lay_apart(dir.path(), 1, &parts("# Journey\n", &[(OLD, &deleted)]));
    (dir, ledgers, deleted)
}

/// Holds that neither a read nor a hold of the ledger is made, each
/// failing in words that hold `said`, and as a ledger that can't be
/// read does: failing as one that isn't there, it would be answered
/// as a quest shared no longer, free to be shared anew.
fn fails_saying(ledgers: &Ledgers, said: &str) {
    let unread = ledgers.read(QUEST).expect_err("no read");
    assert_eq!(unread.kind(), io::ErrorKind::InvalidData, "{unread}");
    let unread = unread.to_string();
    assert!(unread.contains(said), "a read says {said}: {unread}");
    let unheld = ledgers.hold(QUEST).map(|_| ()).expect_err("nor a hold");
    assert_eq!(unheld.kind(), io::ErrorKind::InvalidData, "{unheld}");
    let unheld = unheld.to_string();
    assert!(unheld.contains(said), "a hold says {said}: {unheld}");
}

/// What is kept as read of the ledger under `dir`.
fn kept_as_read(dir: &Path) -> Option<Arc<Ledger>> {
    let kept = read_before();
    kept.get(&file_of(dir)).map(|(_, kept)| Arc::clone(kept))
}

// 12 December: a person's machine held 247 ledgers of 54.4 MB, 33.6 MB
// of it the journey each merge is taken against and the deletions
// forgotten, and wrote one of 3.9 MB whole four times a minute for a
// change of one row. A build that writes those two apart is read by
// this one: a ledger read without them takes a deleted file's stale
// copy as new.
#[test]
fn a_ledger_is_read_with_the_parts_in_the_file_it_names() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let ledgers = kept_with(dir.path(), |_| {});
    let whole = on_disk(dir.path(), QUEST);
    let deleted = Version::default().changed_on("tern");
    lay_apart(dir.path(), 1, &parts("# Journey\n", &[(OLD, &deleted)]));
    let held = ledgers.hold(QUEST).expect("held");
    let joined = Ledger {
        journey: held.ledger.journey.clone(),
        forgotten: BTreeMap::from([(OLD.to_owned(), deleted)]).into(),
        ..whole
    };
    assert_eq!(held.ledger, joined, "whole, and naming no file by then");
    let journey = held.ledger.journey.as_deref();
    assert_eq!(journey, Some("# Journey\n"), "with the file's journey");
    drop(held);
    let there = Version::default().changed_on("skiff");
    lay_apart(dir.path(), 2, &parts("second", &[(GONE, &there)]));
    let read = ledgers.read(QUEST).expect("read");
    assert_eq!(read.journey.as_deref(), Some("second"), "the file named");
    assert_eq!(read.forgotten.get(GONE), Some(&there), "its deletion");
    assert!(!read.forgotten.contains_key(OLD), "and not the other's");
}

// A ledger that names a file holds neither part itself. One that did
// would have them from no build that writes so: the file's stand.
#[test]
fn the_parts_of_a_ledger_that_names_a_file_are_wholly_that_files() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let here = Version::default().changed_on("skiff");
    let ours = here.clone();
    let ledgers = kept_with(dir.path(), move |ledger| {
        ledger.journey = Some("the ledger's".to_owned()).into();
        ledger.forgotten.insert(OLD.to_owned(), ours);
    });
    let there = Version::default().changed_on("tern");
    fs::write(apart(dir.path(), 1), parts("the file's", &[(GONE, &there)])).expect("laid");
    lay_as(dir.path(), |ledger| {
        ledger.insert("apart".to_owned(), json!(1));
    });
    let read = ledgers.read(QUEST).expect("read");
    assert_eq!(read.journey.as_deref(), Some("the file's"), "its journey");
    assert_eq!(read.forgotten.get(GONE), Some(&there), "its deletion");
    assert!(!read.forgotten.contains_key(OLD), "and no other");
    fs::write(apart(dir.path(), 1), b"{} ").expect("laid, holding neither");
    lay_anew(dir.path());
    let read = ledgers.read(QUEST).expect("read");
    assert!(
        read.journey.is_none(),
        "no journey where the file holds none"
    );
    assert!(read.forgotten.is_empty(), "and nothing forgotten");
}

// A ledger writes no journey where it holds none and no deletions
// where none is forgotten: a file of its parts may hold as little.
#[test]
fn a_file_that_holds_one_part_or_neither_is_read() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let ledgers = kept_with(dir.path(), |ledger| {
        ledger.journey = Some("the ledger's".to_owned()).into();
    });
    lay_apart(dir.path(), 1, br##"{"journey": "# Journey\n"}"##);
    let read = ledgers.read(QUEST).expect("read, a journey alone");
    assert_eq!(read.journey.as_deref(), Some("# Journey\n"), "its journey");
    assert!(read.forgotten.is_empty(), "and nothing forgotten");
    let deleted = Version::default().changed_on("tern");
    let alone = json!({"forgotten": {OLD: &deleted}});
    let alone = serde_json::to_vec(&alone).expect("as JSON");
    lay_apart(dir.path(), 2, &alone);
    let read = ledgers.read(QUEST).expect("read, deletions alone");
    assert!(read.journey.is_none(), "no journey");
    assert_eq!(read.forgotten.get(OLD), Some(&deleted), "and a deletion");
    lay_apart(dir.path(), 1, b"{}");
    let read = ledgers.read(QUEST).expect("read, neither");
    assert!(read.journey.is_none(), "no journey");
    assert!(read.forgotten.is_empty(), "and nothing forgotten");
}

// This build writes a ledger whole and names no file in it, so the
// file it read is opened by nothing after and needn't go: no read
// that holds no lock can lose a file to a write.
#[test]
fn a_keep_writes_the_ledger_whole_and_takes_no_file_away() {
    let (dir, ledgers, deleted) = named_one();
    let held = ledgers.hold(QUEST).expect("held");
    held.keep().expect("kept");
    drop(held);
    let whole = on_disk(dir.path(), QUEST);
    assert_eq!(whole.journey.as_deref(), Some("# Journey\n"), "its journey");
    assert_eq!(whole.forgotten.get(OLD), Some(&deleted), "and its deletion");
    let text = fs::read(file_of(dir.path())).expect("its file");
    let text: Value = serde_json::from_slice(&text).expect("as JSON");
    assert_eq!(text.get("apart"), None, "and it names no file");
    assert!(apart(dir.path(), 1).exists(), "the file it read stands");
}

#[test]
fn a_stop_keeps_both_parts_in_its_mark_and_takes_both_files_away() {
    let (dir, ledgers, deleted) = named_one();
    fs::write(apart(dir.path(), 2), b"an older write's").expect("laid");
    ledgers.stop(QUEST).expect("stopped");
    let kept = ledgers.kept_by_stop(QUEST).expect("its mark read");
    let kept = kept.expect("a ledger in the mark");
    assert_eq!(kept.journey.as_deref(), Some("# Journey\n"), "its journey");
    assert_eq!(kept.forgotten.get(OLD), Some(&deleted), "and its deletion");
    let mark = dir.path().join("shared").join(format!("{QUEST}.unshared"));
    let mark = fs::read(mark).expect("the mark's own text");
    let mark: Value = serde_json::from_slice(&mark).expect("as JSON");
    assert_eq!(mark.get("apart"), None, "which names no file");
    assert!(!apart(dir.path(), 1).exists(), "the file it named is gone");
    assert!(!apart(dir.path(), 2).exists(), "and the other");
}

#[test]
fn an_end_takes_both_files_away_with_the_ledger() {
    let (dir, ledgers, _) = named_one();
    fs::write(apart(dir.path(), 2), b"an older write's").expect("laid");
    ledgers.end(QUEST).expect("ended");
    assert!(!ledgers.shares(QUEST), "the ledger is gone");
    assert!(!apart(dir.path(), 1).exists(), "and the file it named");
    assert!(!apart(dir.path(), 2).exists(), "and the other");
}

// A stop or an end cut short between the ledger's going and its
// files' leaves them beside no ledger, where nothing opens them: the
// quest's next end takes them away.
#[test]
fn an_end_of_a_quest_with_no_ledger_takes_both_files_away() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    fs::create_dir_all(dir.path().join("shared")).expect("its folder");
    fs::write(apart(dir.path(), 1), parts("left", &[])).expect("laid");
    fs::write(apart(dir.path(), 2), parts("left", &[])).expect("laid");
    let ledgers = Ledgers::in_state(dir.path());
    ledgers.end(QUEST).expect("ended, with no ledger");
    assert!(!apart(dir.path(), 1).exists(), "the one is gone");
    assert!(!apart(dir.path(), 2).exists(), "and the other");
}

// Read without its file, a ledger that names one would hold no
// deletion forgotten, and a look would take a stale copy of a deleted
// file as new: its read fails, and says the file.
#[test]
fn a_file_a_ledger_names_that_is_gone_fails_the_ledgers_read() {
    let (dir, ledgers, _) = named_one();
    ledgers.read(QUEST).expect("with its file, it is read");
    fs::remove_file(apart(dir.path(), 1)).expect("taken away");
    lay_anew(dir.path());
    fails_saying(&ledgers, &format!("{QUEST}.apart1"));
}

#[test]
fn a_file_a_ledger_names_that_cant_be_read_fails_the_ledgers_read() {
    let (dir, ledgers, _) = named_one();
    ledgers.read(QUEST).expect("with its file, it is read");
    fs::remove_file(apart(dir.path(), 1)).expect("taken away");
    fs::create_dir(apart(dir.path(), 1)).expect("a folder in its place");
    lay_anew(dir.path());
    fails_saying(&ledgers, &format!("{QUEST}.apart1"));
}

#[test]
fn a_file_a_ledger_names_that_holds_no_parts_fails_the_ledgers_read() {
    let (dir, ledgers, _) = named_one();
    ledgers.read(QUEST).expect("with its file, it is read");
    lay_apart(dir.path(), 1, b"{\"forgotten\": \"none\"}");
    fails_saying(&ledgers, &format!("{QUEST}.apart1"));
}

// A reader of two parts that may each be absent takes a list of none
// as neither: a file's parts are read from an object alone.
#[test]
fn a_file_a_ledger_names_that_is_no_object_fails_the_ledgers_read() {
    let (dir, ledgers, _) = named_one();
    ledgers.read(QUEST).expect("with its file, it is read");
    lay_apart(dir.path(), 1, b" []");
    fails_saying(&ledgers, &format!("{QUEST}.apart1"));
    lay_apart(dir.path(), 1, b"[\"it\"]");
    fails_saying(&ledgers, &format!("{QUEST}.apart1"));
}

// A file cut short as its machine stopped holds nothing, or half an
// object: neither reads as a file of no parts.
#[test]
fn a_file_a_ledger_names_that_is_cut_short_fails_the_ledgers_read() {
    let (dir, ledgers, _) = named_one();
    ledgers.read(QUEST).expect("with its file, it is read");
    lay_apart(dir.path(), 1, b"");
    fails_saying(&ledgers, &format!("{QUEST}.apart1"));
    lay_apart(dir.path(), 1, b"{\"journey\": \"# Jou");
    fails_saying(&ledgers, &format!("{QUEST}.apart1"));
}

// A build may write its object after white space, as an indented
// one opens with none and ends with a line's end.
#[test]
fn a_file_whose_object_follows_white_space_is_read() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let ledgers = kept_with(dir.path(), |ledger| {
        ledger.journey = Some("the ledger's".to_owned()).into();
    });
    lay_apart(dir.path(), 1, b" \n\t{\"journey\": \"its own\"}\n");
    let read = ledgers.read(QUEST).expect("read");
    assert_eq!(read.journey.as_deref(), Some("its own"), "the file's");
}

// A part a later build adds is one this build would write the ledger
// without: it reads no file that holds a key but the two it knows.
#[test]
fn a_file_that_holds_a_key_but_the_two_fails_the_ledgers_read() {
    let (dir, ledgers, _) = named_one();
    ledgers.read(QUEST).expect("with its file, it is read");
    lay_apart(dir.path(), 1, br#"{"journey": "it", "more": 1}"#);
    fails_saying(&ledgers, &format!("{QUEST}.apart1"));
}

#[test]
fn a_ledger_that_names_a_file_but_the_two_fails_its_read() {
    let (dir, ledgers, deleted) = named_one();
    ledgers.read(QUEST).expect("naming 1, it is read");
    lay_apart(dir.path(), 3, &parts("# Journey\n", &[(OLD, &deleted)]));
    fails_saying(&ledgers, "names 3");
    lay_apart(dir.path(), 0, &parts("# Journey\n", &[(OLD, &deleted)]));
    fails_saying(&ledgers, "names 0");
}

// A key that is there says a number. One that says nothing isn't
// read as a ledger with no key, which is whole and opens no file.
#[test]
fn a_ledger_whose_key_names_nothing_fails_its_read() {
    let (dir, ledgers, _) = named_one();
    ledgers.read(QUEST).expect("naming 1, it is read");
    lay_as(dir.path(), |ledger| {
        ledger.insert("apart".to_owned(), Value::Null);
    });
    fails_saying(&ledgers, "null");
}

// Read again as it stood, a ledger is the one kept as read then, its
// parts with it: the file it names is sought once, not at each look.
#[test]
fn a_ledger_read_again_as_it_stood_seeks_its_file_no_more() {
    let (dir, ledgers, deleted) = named_one();
    let sought = Rc::new(Cell::new(0_u32));
    let counted = Rc::clone(&sought);
    let _laid = lay_at(&AS_SOUGHT, move || counted.set(counted.get() + 1));
    ledgers.read(QUEST).expect("read, with its file");
    fs::remove_file(apart(dir.path(), 1)).expect("taken away");
    let parsed = PARSED.with(Cell::get);
    let again = ledgers.read(QUEST).expect("read again, as kept");
    assert_eq!(again.forgotten.get(OLD), Some(&deleted), "with its parts");
    assert_eq!(PARSED.with(Cell::get), parsed, "and nothing parsed");
    assert_eq!(sought.get(), 1, "its file sought the once");
}

// Indented, the ledgers of that machine were an eighth longer.
#[test]
fn a_ledger_is_written_on_one_line() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let _ledgers = kept_with(dir.path(), |ledger| {
        ledger.journey = Some("# Journey\n\nA line.\n".to_owned()).into();
    });
    let text = fs::read(file_of(dir.path())).expect("its file");
    assert!(!text.contains(&b'\n'), "no line's end in it");
    let whole = on_disk(dir.path(), QUEST);
    let journey = whole.journey.as_deref();
    assert_eq!(journey, Some("# Journey\n\nA line.\n"), "and it reads back");
}

// A reader holds no lock. As one read a ledger that named a file, the
// quest was ended and shared anew: the file was gone, and the ledger
// that stood was whole.
#[test]
fn a_ledger_written_while_its_file_is_read_is_read_again() {
    let (dir, ledgers, deleted) = named_one();
    let (at, forgotten) = (dir.path().to_owned(), deleted.clone());
    let _laid = lay_at(&AS_PARSED, move || {
        // Once: the read made again finds the ledger whole.
        if apart(&at, 1).exists() {
            fs::remove_file(apart(&at, 1)).expect("taken away");
            lay_as(&at, |ledger| {
                ledger.remove("apart");
                ledger.insert("journey".to_owned(), json!("anew"));
                ledger.insert("forgotten".to_owned(), json!({OLD: &forgotten}));
            });
        }
    });
    let read = ledgers.read(QUEST).expect("read");
    assert_eq!(read.journey.as_deref(), Some("anew"), "the one that stands");
    assert_eq!(read.forgotten.get(OLD), Some(&deleted), "and its deletion");
}

// As one read a ledger that named a file, the quest was ended: the
// ledger went, then its files. It reads as a quest shared no longer,
// not as a ledger whose file can't be read.
#[test]
fn a_ledger_gone_while_its_file_is_read_reads_as_none() {
    let (dir, ledgers, _) = named_one();
    let at = dir.path().to_owned();
    let _laid = lay_at(&AS_PARSED, move || {
        fs::remove_file(file_of(&at)).expect("the ledger taken away");
        fs::remove_file(apart(&at, 1)).expect("then its file");
    });
    let looked = ledgers.look(QUEST).expect("looked at");
    assert_eq!(*looked, Ledger::default(), "no ledger");
}

/// Writes the ledger under `dir` twice as a build that keeps the parts
/// apart does: the file it does not name, then the ledger naming it.
/// The second leaves the file the first ledger named holding a newer
/// journey, and a ledger that names it and a folder of scratch.
fn write_twice(dir: &Path) {
    lay_apart(dir, 2, &parts("second", &[]));
    fs::write(apart(dir, 1), parts("third", &[])).expect("written");
    lay_as(dir, |ledger| {
        ledger.insert("apart".to_owned(), json!(1));
        ledger.insert("scratch".to_owned(), json!(["later"]));
    });
}

/// Reads the ledger with [`write_twice`] done once at `point` of the
/// read, and holds what is read to the newer pair, whole.
fn reads_the_newer_pair(point: &'static LocalKey<Laid>) {
    let (dir, ledgers, _) = named_one();
    let at = dir.path().to_owned();
    let mut written = false;
    let _laid = lay_at(point, move || {
        if !written {
            written = true;
            write_twice(&at);
        }
    });
    let read = ledgers.read(QUEST).expect("read");
    assert_eq!(read.journey.as_deref(), Some("third"), "the newer parts");
    assert!(
        read.scratch.contains("later"),
        "with the ledger they are of"
    );
}

// A reader that opened a ledger two writes old finds a newer write's
// parts in the file it named.
#[test]
fn no_older_ledger_is_read_with_a_newer_file() {
    reads_the_newer_pair(&AS_PARSED);
}

// The ledger's stamp is read again once the file it named is read,
// not before: written between the two, the pair would be handed back
// with the stamp found standing.
#[test]
fn a_ledger_written_as_its_file_is_sought_is_read_again() {
    reads_the_newer_pair(&AS_SOUGHT);
}

// A ledger's lines are read once its whole is parsed. A whole written
// between the two is another whole than the lines follow: read as
// one, the lines of the whole before it would be made in it.
#[test]
fn a_ledger_written_whole_while_its_lines_are_read_is_read_again() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let ledgers = kept_with(dir.path(), |_| {});
    let mut held = ledgers.hold(QUEST).expect("held");
    held.ledger.files.insert(OLD.to_owned(), Entry::default());
    held.keep().expect("kept");
    drop(held);
    assert!(
        fs::symlink_metadata(file_of(dir.path()).with_extension("since")).is_ok(),
        "the control: the second keep's change stands as a line, and not in the whole"
    );
    // So this process parses the whole again.
    lay_anew(dir.path());
    let at = dir.path().to_owned();
    let mut written = false;
    let _laid = lay_at(&AS_PARSED, move || {
        if !written {
            written = true;
            lay_as(&at, |ledger| {
                let before = ledger.get("whole").and_then(Value::as_u64);
                ledger.insert("whole".to_owned(), json!(before.map_or(1, |was| was + 1)));
                ledger.insert("journey".to_owned(), json!("anew"));
            });
        }
    });
    let read = ledgers.read(QUEST).expect("read");
    assert_eq!(
        (read.journey.as_deref(), read.files.get(OLD)),
        (Some("anew"), None),
        "the whole that stands, with no line of the whole before it made in it"
    );
}

// One written under every read is read again four times and no more:
// that read fails, saying so, and nothing is kept as read of it.
#[test]
fn a_ledger_written_under_each_read_fails_that_read_alone() {
    let (dir, ledgers, deleted) = named_one();
    let parsed = || PARSED.with(Cell::get);
    let at = dir.path().to_owned();
    let laid = lay_at(&AS_PARSED, move || lay_anew(&at));
    let (before, kept) = (parsed(), kept_as_read(dir.path()));
    let kept = kept.expect("the ledger as this process wrote it");
    let unread = ledgers.read(QUEST).expect_err("no read");
    assert_ne!(unread.kind(), io::ErrorKind::NotFound, "a ledger is there");
    let unread = unread.to_string();
    assert!(unread.contains("written again"), "it says so: {unread}");
    assert_eq!(parsed() - before, 5, "read once, and four times again");
    let after = kept_as_read(dir.path()).expect("what was kept before");
    assert!(Arc::ptr_eq(&kept, &after), "and nothing was kept of it");
    drop(laid);
    let read = ledgers.read(QUEST).expect("the next read is made");
    assert_eq!(read.forgotten.get(OLD), Some(&deleted), "with its parts");
    assert_eq!(parsed() - before, 6, "parsed anew");
}

// A stop's mark holds the ledger whole. One that named a file would
// name one the stop took away: taken as unread, every file would
// start at nothing, so it is taken as it stands, without the two
// parts, and the log says so.
#[test]
fn a_stops_mark_that_names_a_file_is_taken_without_its_parts() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let ledgers = kept_with(dir.path(), |_| {});
    let whole = on_disk(dir.path(), QUEST);
    lay_apart(dir.path(), 1, &parts("# Journey\n", &[]));
    let mark = dir.path().join("shared").join(format!("{QUEST}.unshared"));
    fs::copy(file_of(dir.path()), mark).expect("a mark that names a file");
    let kept = ledgers.kept_by_stop(QUEST).expect("its mark read");
    assert_eq!(kept, Some(whole), "each file as it held it, naming none");
    let said = crate::lines::said();
    let said: Vec<_> = said
        .iter()
        .filter(|line| line.contains("starts again without them"))
        .collect();
    assert_eq!(said.len(), 1, "and said once: {said:?}");
}

// A ledger that names no file is whole. This build leaves the file
// it read where it wrote the ledger whole, and a stop cut short may
// leave one beside no ledger: neither is any ledger's by then.
#[test]
fn a_file_no_ledger_names_is_opened_by_none() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    fs::create_dir_all(dir.path().join("shared")).expect("its folder");
    fs::write(apart(dir.path(), 1), b"no ledger's parts").expect("laid");
    let there = Version::default().changed_on("skiff");
    let sound = parts("a file's that was left", &[(GONE, &there)]);
    fs::write(apart(dir.path(), 2), sound).expect("laid, sound");
    let ledgers = Ledgers::in_state(dir.path());
    let held = ledgers.hold(QUEST).expect("held, beside no ledger");
    assert_eq!(held.ledger, Ledger::default(), "none is made of them");
    drop(held);
    let deleted = Version::default().changed_on("tern");
    let ours = deleted.clone();
    let ledgers = kept_with(dir.path(), move |ledger| {
        ledger.journey = Some("the ledger's".to_owned()).into();
        ledger.forgotten.insert(OLD.to_owned(), ours);
    });
    lay_anew(dir.path());
    let read = ledgers.read(QUEST).expect("read, beside a whole ledger");
    assert_eq!(read.journey.as_deref(), Some("the ledger's"), "its journey");
    let forgotten: Vec<_> = read.forgotten.iter().collect();
    assert_eq!(
        forgotten,
        [(&OLD.to_owned(), &deleted)],
        "its deletion alone"
    );
}

// A ledger that can't be taken away still names its file: taken away,
// the ledger would be read with neither part. A stop ends so too.
#[test]
fn an_end_that_cant_take_the_ledger_away_leaves_the_file_it_names() {
    let (dir, ledgers, _) = named_one();
    let held = ledgers.hold(QUEST).expect("held");
    // A folder where the ledger's file was isn't taken away as one.
    fs::remove_file(file_of(dir.path())).expect("taken away");
    fs::create_dir(file_of(dir.path())).expect("a folder in its place");
    ledgers
        .end_held(QUEST, &held)
        .expect_err("the ledger stays");
    assert!(apart(dir.path(), 1).exists(), "and so does its file");
}
