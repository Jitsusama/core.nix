//! What a line says of a file that a worker or another machine
//! holds as this machine does: that a read makes again each value
//! a keep left in the ledger, whichever of its maps holds it and
//! whether or not it is the file's own as `files` holds it; that
//! a value which is the file's own is said by the file's key
//! alone, in a part of the line a build from before passes by;
//! and that such a part which `files` can't make again is no line.

use super::journalled::{journalled, line_saying, whole_named};
use super::*;

/// A worker given the hypha.
const WORKER: &str = "tern";

/// A second worker given it.
const SECOND: &str = "osprey";

/// Another machine that shares it.
const MACHINE: &str = "wren";

/// Three files of its record.
const ONE: &str = "record/attachments/one.md";
const TWO: &str = "record/attachments/two.md";
const THREE: &str = "record/attachments/three.md";

/// One change of a ledger, with what it is, as an assert says it.
type Move = (&'static str, fn(&mut Ledger));

/// A file holding `text`, changed once more on skiff than `was`.
fn written(text: &str, was: &Entry) -> Entry {
    Entry {
        version: was.version.changed_on("skiff"),
        ..holding(text)
    }
}

/// A folder of state whose ledger was kept whole, holding the three
/// files and naming the machine that shares it, and its ledgers: a
/// keep after it that names no machine anew adds a line.
fn kept_with_files() -> (tempfile::TempDir, Ledgers) {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let ledgers = Ledgers::in_state(dir.path());
    kept(&ledgers, |ledger| {
        for key in [ONE, TWO, THREE] {
            let file = written(key, &Entry::default());
            ledger.files.insert(key.to_owned(), file);
        }
        ledger.theirs.insert(MACHINE.to_owned(), BTreeMap::new());
    });
    (dir, ledgers)
}

/// The file `key` as `ledger` holds it.
fn file_of(ledger: &Ledger, key: &str) -> Entry {
    ledger.files.get(key).cloned().unwrap_or_default()
}

/// The hash `ledger` holds the file `key` under.
fn hash_of(ledger: &Ledger, key: &str) -> String {
    file_of(ledger, key).hash.unwrap_or_default()
}

/// Keeps in `ledger` that `worker` read the file `key` as `state`.
fn read_as(ledger: &mut Ledger, worker: &str, key: &str, state: State) {
    let read = ledger.read.entry(worker.to_owned()).or_default();
    read.insert(key.to_owned(), state);
}

/// Keeps in `ledger` that `worker` last held the file `key` under
/// `hash`.
fn built_on_as(ledger: &mut Ledger, worker: &str, key: &str, hash: String) {
    let held_by = ledger.held_by.entry(worker.to_owned()).or_default();
    held_by.insert(key.to_owned(), hash);
}

/// Keeps in `ledger` that `worker` was sent the file `key` under
/// each of `hashes`.
fn sent_as(ledger: &mut Ledger, worker: &str, key: &str, hashes: Vec<String>) {
    let sent = ledger.sent.entry(worker.to_owned()).or_default();
    sent.insert(key.to_owned(), hashes);
}

/// Keeps in `ledger` that the machine sharing it holds the file
/// `key` as `state`.
fn theirs_as(ledger: &mut Ledger, key: &str, state: State) {
    let theirs = ledger.theirs.entry(MACHINE.to_owned()).or_default();
    theirs.insert(key.to_owned(), state);
}

/// Keeps in every map a line may say as `files` does that the file
/// `key` is held as `ledger` holds it: read by `worker`, last held
/// by it, sent it once, and held by the machine sharing the ledger.
fn held_as_files(ledger: &mut Ledger, worker: &str, key: &str) {
    let (state, hash) = (file_of(ledger, key).state(), hash_of(ledger, key));
    read_as(ledger, worker, key, state.clone());
    built_on_as(ledger, worker, key, hash.clone());
    sent_as(ledger, worker, key, vec![hash]);
    theirs_as(ledger, key, state);
}

/// Keeps of [`THREE`] what `files` doesn't hold of it: a copy read
/// and held by the machine that is another text's, an older hash
/// its worker's write is built on, and two copies sent; and beside
/// it, of [`ONE`], what a second worker holds as `files` does.
fn held_otherwise_beside(ledger: &mut Ledger) {
    let other = holding("another text").state();
    let older = other.hash.clone().unwrap_or_default();
    read_as(ledger, WORKER, THREE, other.clone());
    built_on_as(ledger, WORKER, THREE, older.clone());
    sent_as(ledger, WORKER, THREE, vec![older, hash_of(ledger, THREE)]);
    theirs_as(ledger, THREE, other);
    let state = file_of(ledger, ONE).state();
    read_as(ledger, SECOND, ONE, state);
    built_on_as(ledger, SECOND, ONE, hash_of(ledger, ONE));
}

/// Changes [`ONE`] and keeps it as read and held by the worker as
/// changed, in the one keep.
fn changed_and_held(ledger: &mut Ledger) {
    let anew = written("one, anew", &file_of(ledger, ONE));
    ledger.files.insert(ONE.to_owned(), anew);
    held_as_files(ledger, WORKER, ONE);
}

/// Holds [`TWO`] deleted, and keeps the machine as holding it
/// deleted too.
fn deleted_with_theirs(ledger: &mut Ledger) {
    let gone = Entry {
        hash: None,
        seen: None,
        ..written("", &file_of(ledger, TWO))
    };
    theirs_as(ledger, TWO, gone.state());
    ledger.files.insert(TWO.to_owned(), gone);
}

/// Lets go what the worker read of [`ONE`], and the second worker
/// whole.
fn workers_let_go(ledger: &mut Ledger) {
    if let Some(read) = ledger.read.get_mut(WORKER) {
        read.remove(ONE);
    }
    ledger.read.remove(SECOND);
    ledger.held_by.remove(SECOND);
}

#[test]
fn each_line_a_keep_adds_lays_back_the_ledger_it_was_made_from() {
    let (dir, ledgers) = kept_with_files();
    let whole = fs::read(whole_at(dir.path())).expect("the whole read");
    let moves: [Move; 9] = [
        ("a file read as files holds it", |ledger| {
            let state = file_of(ledger, ONE).state();
            read_as(ledger, WORKER, ONE, state);
        }),
        ("a file last held under the hash files holds", |ledger| {
            built_on_as(ledger, WORKER, ONE, hash_of(ledger, ONE));
        }),
        ("a file sent once, under the hash files holds", |ledger| {
            sent_as(ledger, WORKER, ONE, vec![hash_of(ledger, ONE)]);
        }),
        ("a file a machine holds as files holds it", |ledger| {
            let state = file_of(ledger, ONE).state();
            theirs_as(ledger, ONE, state);
        }),
        ("one file held so in all four maps at once", |ledger| {
            held_as_files(ledger, WORKER, TWO);
        }),
        (
            "a file held otherwise beside one held so",
            held_otherwise_beside,
        ),
        ("a file changed and held as changed", changed_and_held),
        ("a file deleted here and there", deleted_with_theirs),
        ("a key and a worker let go", workers_let_go),
    ];
    for (what, moved) in moves {
        kept(&ledgers, moved);
        let held = Ledger::clone(&ledgers.look(QUEST).expect("looked"));
        assert_eq!(
            on_disk(dir.path(), QUEST),
            held,
            "a process that never read the ledger reads it as it was kept, after {what}"
        );
    }
    assert_eq!(
        fs::read(whole_at(dir.path())).expect("the whole read"),
        whole,
        "each of them was kept as a line: the whole stands as it was first written"
    );
}

/// What a line says moved under `key` of `machine` in `map`: that
/// it now holds `held`, written as JSON.
fn under(map: &str, machine: &str, key: &str, held: &str) -> String {
    format!("\"{map}\":{{\"{machine}\":{{\"{key}\":{held}}}}}")
}

#[test]
fn a_line_that_says_each_value_whole_is_read_as_it_says() {
    let (dir, ledgers) = kept_with_files();
    let file = file_of(&ledgers.look(QUEST).expect("looked"), ONE);
    let hash = file.hash.clone().unwrap_or_default();
    let state = serde_json::to_string(&file.state()).expect("a state is written as JSON");
    let moved = [
        under("read", WORKER, ONE, &state),
        under("held_by", WORKER, ONE, &format!("\"{hash}\"")),
        under("sent", WORKER, ONE, &format!("[\"{hash}\"]")),
        under("theirs", MACHINE, ONE, &state),
    ];
    let moved = format!("{{{}}}", moved.join(","));
    let follows = whole_named(dir.path());
    journalled(dir.path(), &line_saying(QUEST, &follows, 1, &moved));
    let read = on_disk(dir.path(), QUEST);
    assert_eq!(
        read.read.get(WORKER).and_then(|read| read.get(ONE)),
        Some(&file.state()),
        "what the worker read, said whole as a build before wrote it, is read"
    );
    assert_eq!(
        read.built_on(WORKER, ONE),
        Some(hash.as_str()),
        "and the copy its next write is built on"
    );
    assert!(
        read.sent_since(WORKER, ONE, &hash),
        "and the copy it was sent"
    );
    assert_eq!(
        read.theirs.get(MACHINE).and_then(|theirs| theirs.get(ONE)),
        Some(&file.state()),
        "and what the machine sharing the ledger holds"
    );
}

/// Has the worker sent [`ONE`] as `ledger` holds it and say it
/// holds it so, and the machine sharing the ledger say the same:
/// what a file that crosses to each leaves in a ledger.
fn crossed(ledger: &mut Ledger) {
    let said = BTreeMap::from([(ONE.to_owned(), file_of(ledger, ONE).state())]);
    assert!(ledger.sends(WORKER, ONE), "the file is sent the worker");
    assert!(
        ledger.read_by(WORKER, said.clone()),
        "which says it holds it"
    );
    assert!(ledger.heard(MACHINE, said), "and the machine says so too");
}

/// The last line of the journal under `dir`.
fn last_line(dir: &Path) -> String {
    let journal = fs::read_to_string(journal_at(dir)).expect("the journal read");
    let last = journal.lines().rfind(|line| !line.is_empty());
    last.expect("the journal holds a line").to_owned()
}

/// Puts `line` in the place of the last line of the journal under
/// `dir`.
fn last_line_put(dir: &Path, line: &str) {
    let journal = fs::read_to_string(journal_at(dir)).expect("the journal read");
    let ends = journal.trim_end_matches('\n');
    let before = ends.rfind('\n').map_or(0, |at| at + 1);
    let kept = journal.get(..before).unwrap_or_default();
    fs::write(journal_at(dir), format!("{kept}{line}\n")).expect("the journal written");
}

#[test]
fn a_file_held_as_files_holds_it_is_said_in_a_line_by_its_key_alone() {
    let (dir, ledgers) = kept_with_files();
    kept(&ledgers, crossed);
    let held = Ledger::clone(&ledgers.look(QUEST).expect("looked"));
    let (line, hash) = (last_line(dir.path()), hash_of(&held, ONE));
    assert!(
        !line.contains(&hash),
        "the line says the file's hash nowhere, since `files` holds it: {line}"
    );
    assert_eq!(
        line.matches(ONE).count(),
        2,
        "and names the file once for the worker and once for the machine: {line}"
    );
    assert_eq!(
        on_disk(dir.path(), QUEST),
        held,
        "and a read makes again what the keep left of each"
    );
}

#[test]
fn a_build_that_passes_the_part_by_reads_the_files_and_nothing_held_as_they_are() {
    let (dir, ledgers) = kept_with_files();
    kept(&ledgers, |ledger| {
        let anew = written("one, anew", &file_of(ledger, ONE));
        ledger.files.insert(ONE.to_owned(), anew);
        crossed(ledger);
    });
    let held = Ledger::clone(&ledgers.look(QUEST).expect("looked"));
    let line = last_line(dir.path());
    let part = line.find(",\"as_files\":");
    assert!(
        part.is_some(),
        "the line says what is held as `files` holds it in a part of its own, its last: {line}"
    );
    // A part of a line that a build knows none of is passed by, so
    // such a build reads the line as it stands without the part.
    let older = line.get(..part.unwrap_or_default()).unwrap_or_default();
    last_line_put(dir.path(), &format!("{older}}}}}"));
    let read = on_disk(dir.path(), QUEST);
    assert_eq!(
        read.files, held.files,
        "a build that passes the part by reads every file's own state"
    );
    assert_eq!(
        read.read.get(WORKER).and_then(|read| read.get(ONE)),
        None,
        "and nothing of what the worker read"
    );
    assert_eq!(
        read.built_on(WORKER, ONE),
        None,
        "nor a copy its next write is built on, so that write is put beside and not taken"
    );
    assert!(
        !read.sent_since(WORKER, ONE, &hash_of(&held, ONE)),
        "nor the copy it was sent, so the file goes to it a second time"
    );
    assert_eq!(
        read.theirs.get(MACHINE).and_then(|theirs| theirs.get(ONE)),
        None,
        "nor what the machine holds, which it says again as it links"
    );
}

#[test]
fn a_line_whose_part_names_what_files_cant_make_is_passed_over() {
    let parts = [
        (
            "a file the ledger holds none of",
            under("as_files", WORKER, "record/attachments/none.md", "\"r\""),
        ),
        (
            "a letter that names no map",
            under("as_files", WORKER, ONE, "\"x\""),
        ),
    ];
    for (what, part) in parts {
        let (dir, ledgers) = kept_with_files();
        let first = file_of(&ledgers.look(QUEST).expect("looked"), ONE);
        let anew = written("one, anew", &first);
        let anew = serde_json::to_string(&anew).expect("an entry is written as JSON");
        let follows = whole_named(dir.path());
        let unread = line_saying(QUEST, &follows, 1, &format!("{{{part}}}"));
        journalled(dir.path(), &unread);
        let changed = format!("{{\"files\":{{\"{ONE}\":{anew}}}}}");
        journalled(dir.path(), &line_saying(QUEST, &follows, 2, &changed));
        assert_eq!(
            on_disk(dir.path(), QUEST).files.get(ONE),
            Some(&first),
            "a line whose part names {what} doesn't read, so it and the line after it are \
             passed over"
        );
    }
}
