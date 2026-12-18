//! A reading of the presences is made anew by looking at the files
//! that moved, each named by a write of the store's own or by its
//! watch, and the folder is listed whole only at the first reading,
//! while no watch stands, where a watch failed, overflowed or told
//! of the folder itself, and a minute after its last listing.
//!
//! The measure these hold: a node of some 300 presences listed the
//! folder and looked at every file at each presence kept, about 33
//! times a second on a laptop, a sixteenth of all the node spent.
//! Each case is red where every reading made anew lists the folder,
//! and says beside it the fault of its own that turns it red.

use std::fs;
use std::io;
use std::path::Path;
use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError, mpsc};
use std::time::{Duration, Instant};

use notify::event::{Flag, MetadataKind, ModifyKind};
use notify::{Event, EventKind, RecommendedWatcher, RecursiveMode};
use serde_json::{Value, json};

use super::super::moved::WHOLE_EVERY;
use super::super::{Folders, moves};
use super::{read_as, scanned, store, write_over};
use crate::store::{Changes, Store};

#[cfg(target_os = "linux")]
mod closed;

/// Longer than a watch takes to tell of a change on a loaded machine,
/// so a case that would hang fails.
const WITHIN: Duration = Duration::from_secs(30);

/// A store whose changes are watched, with what keeps them coming.
/// Each case that asks for one runs in a runtime: a Mac, where no
/// process can be watched, judges the sessions from a task as a
/// store's changes are read, and refuses the read where no runtime
/// stands. Each takes `#[tokio::test]` as it stands, whose runtime
/// has the one thread: with no case awaiting, that task is never
/// run, so a Mac's case is told what a Linux's is, what the
/// folder's watch tells. One given more threads would be told by
/// that task as well. A case with no runtime is refused by the
/// store's own read on every machine, since the gate that weighs a
/// change is a Linux's, whose read would else let it by.
fn watched() -> (tempfile::TempDir, Folders, Changes) {
    let (dir, store) = store();
    let changes = store.changes().expect("the store tells its changes");
    (dir, store, changes)
}

/// What another machine says of its session `session`.
fn far(session: &str) -> Value {
    json!({"session": session, "machine": "tern"})
}

/// Keeps in `store` what tern says of `session`, under `title`.
fn put(store: &Folders, session: &str, title: &str) {
    let said = json!({"session": session, "title": title});
    store.put_presence(session, "tern", &said).expect("kept");
}

/// The sessions `store`'s reading holds, in order.
fn sessions(store: &Folders) -> Vec<String> {
    let reading = store.reading();
    let mut sessions: Vec<String> = (reading.presences.iter())
        .map(|one| one.session.clone())
        .collect();
    sessions.sort();
    sessions
}

/// The title `store`'s reading holds of `session`.
fn title(store: &Folders, session: &str) -> Option<String> {
    let reading = store.reading();
    let one = reading
        .presences
        .iter()
        .find(|one| one.session == session)?;
    Some(one.body.get("title")?.as_str()?.to_owned())
}

/// Waits until `met`, as a watch tells of a change: `what` is the
/// failure where it isn't [`WITHIN`].
fn until(what: &str, met: impl Fn() -> bool) {
    let by = Instant::now() + WITHIN;
    while !met() {
        assert!(Instant::now() < by, "{what}, within {WITHIN:?}");
        std::thread::sleep(Duration::from_millis(2));
    }
}

/// Whether `word`, said by a watch of `folder`, may be of any file
/// in it, so the store rightly lists the folder whole at its next
/// look: the watch failed or overflowed, named nothing, or told of
/// the folder itself.
fn of_any_file(word: &notify::Result<Event>, folder: &Path) -> bool {
    match word {
        Err(_) => true,
        Ok(event) if event.need_rescan() => true,
        Ok(event) if matches!(event.kind, EventKind::Access(_)) => false,
        Ok(event) => event.paths.is_empty() || event.paths.iter().any(|path| path == folder),
    }
}

/// What a watch said, as the case that made it keeps it.
#[derive(Default)]
struct Said {
    /// Each word, in the order said.
    words: Vec<String>,
    /// How many of them may be of any file ([`of_any_file`]).
    asked: usize,
    /// Whether one of those was said since the folder was last
    /// listed whole, so the next look rightly lists it.
    owed: bool,
    /// When the case began the last reading that listed it whole.
    listed: Option<Instant>,
}

/// A store whose presence folder is watched by a watch the case
/// made, so the case is handed each word it says.
struct Heard {
    store: Folders,
    said: Arc<Mutex<Said>>,
    /// In this order, as the store's own are dropped: the watch
    /// stops standing before its watcher goes.
    _watch: (crate::store::reading::Watching, RecommendedWatcher),
}

/// Watches `store`'s `presence` folder as the store's own watch
/// does, a watcher of the same making telling the store of each
/// word by the same call, and keeps each word first. No watch of
/// the store's own stands beside it, which would be told words the
/// case never is.
///
/// A case that waits on a watch is handed its words so, since a
/// watch may say one that is of any file at any time, and the
/// store then rightly lists the folder whole: a Mac's tells of
/// what moved before it began, the folder's own making among it.
/// Such a listing is no fault, and one no word asked for is
/// ([`Heard::sessions`]); a round it falls in shows nothing of a
/// file read by its name, so the round is made again
/// ([`Heard::named_throughout`]).
fn heard(store: &Folders, presence: &Path) -> Heard {
    let said = Arc::new(Mutex::new(Said::default()));
    let (kept, reading) = (Arc::clone(&said), Arc::clone(&store.reading));
    let folder = presence.to_path_buf();
    let mut watcher = crate::watching::watcher(move |word: notify::Result<Event>| {
        // Held until the store is told, so no reading of the case's
        // falls between a word kept and the store's hearing of it.
        let mut said = kept.lock().unwrap_or_else(PoisonError::into_inner);
        said.words.push(format!("{word:?}"));
        if of_any_file(&word, &folder) {
            said.asked += 1;
            said.owed = true;
        }
        moves(&reading, &folder, &word);
    })
    .expect("a watcher");
    let new = [(presence.to_path_buf(), RecursiveMode::NonRecursive)];
    let took = crate::watching::watch_all(&mut watcher, &[], &new);
    assert_eq!(took, [true], "the presence folder is watched");
    Heard {
        store: store.clone(),
        said,
        _watch: (store.reading.watch(), watcher),
    }
}

impl Heard {
    /// What the watch has said so far, held from the watch while
    /// it is read: whole whether or not a reading's assert failed
    /// under it.
    fn said(&self) -> MutexGuard<'_, Said> {
        self.said.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// The sessions the store's reading holds, in order, no word of
    /// the watch falling within the reading. One that lists the
    /// folder whole is the fault, unless a word since the last
    /// listing may be of any file or [`WHOLE_EVERY`] has passed
    /// since the case began the reading that last listed it.
    fn sessions(&self) -> Vec<String> {
        let mut said = self.said();
        let (listed, began) = (self.store.presence_listings(), Instant::now());
        let sessions = sessions(&self.store);
        if self.store.presence_listings() > listed {
            let since = |last: Instant| Instant::now().saturating_duration_since(last);
            let due = said.listed.is_none_or(|last| since(last) >= WHOLE_EVERY);
            assert!(
                said.owed || due,
                "the folder is listed whole though no word its watch said since \
                 its last listing may be of any file: {:#?}",
                said.words
            );
            said.owed = false;
            said.listed = Some(began);
        }
        sessions
    }

    /// Whether the store's reading holds `session` ([`Self::sessions`]).
    fn holds(&self, session: &str) -> bool {
        self.sessions().iter().any(|one| one == session)
    }

    /// How many words the watch has said that may be of any file.
    fn asked(&self) -> usize {
        self.said().asked
    }

    /// What `round` answers, given its number from one, the first
    /// time the watch says no word within it that may be of any
    /// file: no listing is owed in such a round, so each reading
    /// in it is of the files named alone.
    fn named_throughout<T>(&self, round: impl Fn(u32) -> T) -> T {
        let by = Instant::now() + WITHIN;
        let mut number = 0;
        loop {
            number += 1;
            let asked = self.asked();
            let shown = round(number);
            if self.asked() == asked {
                return shown;
            }
            assert!(
                Instant::now() < by,
                "a round in which each word of the watch names its file, within \
                 {WITHIN:?}: it said {:#?}",
                self.said().words
            );
        }
    }
}

// Its own fault: a read of a store's changes that lets a case with
// no runtime by on a Linux, which fails only once a Mac builds it.
#[test]
#[should_panic(expected = "runs in a runtime, which a Mac's read needs")]
fn a_case_with_no_runtime_is_refused_a_stores_changes() {
    let (_dir, store) = store();
    let _refused = store.changes();
}

// Its own fault: a write of the store's that names no file, so the
// reading after it lists the folder to find what was written.
#[tokio::test]
async fn a_presence_this_store_writes_is_read_by_its_name_with_no_listing() {
    let (_dir, store, _changes) = watched();
    for session in ["s-one", "s-two", "s-three"] {
        put(&store, session, "first");
    }
    assert_eq!(
        sessions(&store),
        ["s-one", "s-three", "s-two"],
        "the first reading lists the folder"
    );
    let listed = store.presence_listings();
    for round in ["second", "third", "fourth"] {
        put(&store, "s-two", round);
        assert_eq!(
            title(&store, "s-two").as_deref(),
            Some(round),
            "a write of the store's own is read by the next reading"
        );
    }
    store.remove_presence("s-three", "tern").expect("let go");
    assert_eq!(
        sessions(&store),
        ["s-one", "s-two"],
        "one the store let go is read as gone"
    );
    assert_eq!(
        store.presence_listings() - listed,
        0,
        "three writes and a let-go of the store's own, each read by its name"
    );
}

// Its own fault: a file the watch names that isn't looked at, so
// another process's write waits for the minute's listing; or a
// removal that keeps what was kept of its file. A listing no word
// of the watch asked for is that fault, at whichever reading
// makes it ([`heard`]).
#[tokio::test]
async fn a_file_another_process_writes_or_takes_away_is_read_by_its_name() {
    let (dir, store) = store();
    let presence = dir.path().join("mesh/presence");
    let heard = heard(&store, &presence);
    put(&store, "s-own", "first");
    assert_eq!(heard.sessions(), ["s-own"], "the first reading");
    let opened = heard.named_throughout(|round| {
        let session = format!("s-far-{round}");
        let parsed = store.facts_parsed();
        write_over(&presence, &session, &far(&session));
        until("the file another process wrote is read", || {
            heard.holds(&session)
        });
        let opened = store.facts_parsed() - parsed;
        fs::remove_file(presence.join(format!("{session}.json"))).expect("taken away");
        until("the file taken away reads as gone", || {
            !heard.holds(&session)
        });
        assert_eq!(heard.sessions(), ["s-own"], "and what stood is kept");
        opened
    });
    assert_eq!(opened, 1, "only the file named is opened");
}

// Its own fault: a staged name taken for an event that names no
// file of the folder, so each staged write lists the folder whole:
// a listing no word of the watch asked for ([`heard`]).
#[tokio::test]
async fn a_staged_name_names_nothing_and_its_rename_names_the_file() {
    let (dir, store) = store();
    let presence = dir.path().join("mesh/presence");
    let heard = heard(&store, &presence);
    put(&store, "s-own", "first");
    assert_eq!(heard.sessions(), ["s-own"], "the first reading");
    heard.named_throughout(|round| {
        let (session, after) = (format!("s-far-{round}"), format!("s-after-{round}"));
        let staged = presence.join(format!(".{session}.json.4242.0.mycelium.tmp"));
        fs::write(&staged, far(&session).to_string()).expect("staged");
        // A watch tells in the order things were written, so once a
        // file written after it is read, the staged one was told of.
        write_over(&presence, &after, &far(&after));
        until("the file written after the staged one is read", || {
            heard.holds(&after)
        });
        assert!(!heard.holds(&session), "a staged file is no presence");
        fs::rename(&staged, presence.join(format!("{session}.json"))).expect("renamed into place");
        until("the file renamed into place is read", || {
            heard.holds(&session)
        });
    });
}

// Its own fault: a watch that failed, overflowed, told of the folder
// itself or named nothing at all, read as having named every file
// that moved, so what it missed waits for the minute's listing.
#[tokio::test]
async fn a_watch_that_may_have_missed_a_change_has_the_folder_listed_whole() {
    let (dir, store, _changes) = watched();
    let presence = dir.path().join("mesh/presence");
    put(&store, "s-own", "first");
    assert_eq!(sessions(&store), ["s-own"], "the first reading");
    let listed = store.presence_listings();
    let permissions = EventKind::Modify(ModifyKind::Metadata(MetadataKind::Permissions));
    let missed = [
        ("failed", Err(notify::Error::generic("the watch failed"))),
        (
            "overflowed",
            Ok(Event::new(EventKind::Other).set_flag(Flag::Rescan)),
        ),
        (
            "told of the folder itself",
            Ok(Event::new(permissions).add_path(presence.clone())),
        ),
        ("named nothing", Ok(Event::new(EventKind::Any))),
    ];
    let mut whole = 0;
    for (how, event) in missed {
        put(&store, "s-own", how);
        assert_eq!(
            title(&store, "s-own").as_deref(),
            Some(how),
            "a write read by its name"
        );
        assert_eq!(
            store.presence_listings() - listed,
            whole,
            "a write of the store's own lists nothing, before the watch {how}"
        );
        moves(&store.reading, &presence, &event);
        whole += 1;
        assert_eq!(sessions(&store), ["s-own"], "read again");
        assert_eq!(
            store.presence_listings() - listed,
            whole,
            "the folder is listed whole once the watch {how}"
        );
    }
}

// Its own fault: a folder listed whole at no time but its first
// reading, so a change no watch told of is never found; or one
// listed again before its minute has passed.
#[tokio::test]
async fn the_folder_is_listed_whole_a_minute_after_its_last_listing_and_not_before() {
    let (_dir, store, _changes) = watched();
    put(&store, "s-one", "first");
    put(&store, "s-two", "first");
    let start = Instant::now();
    let both = read_as(&["s-one", "s-two"], true);
    assert_eq!(scanned(&store, start, 0), both, "the first reading");
    let listed = store.presence_listings();
    for seconds in [1, 30, 59] {
        assert_eq!(scanned(&store, start, seconds), both, "both stand");
    }
    assert_eq!(
        store.presence_listings() - listed,
        0,
        "told of nothing, a look inside the minute lists nothing"
    );
    assert_eq!(scanned(&store, start, 60), both, "both stand");
    assert_eq!(
        store.presence_listings() - listed,
        1,
        "a minute after the last listing the folder is listed whole"
    );
    for seconds in [61, 119] {
        assert_eq!(scanned(&store, start, seconds), both, "both stand");
    }
    assert_eq!(
        store.presence_listings() - listed,
        1,
        "and the next minute runs from that listing"
    );
    assert_eq!(scanned(&store, start, 120), both, "both stand");
    assert_eq!(
        store.presence_listings() - listed,
        2,
        "a minute after that one it is listed again"
    );
}

// Its own fault: a file the minute's listing finds moved that goes
// unsaid, said at each one, or counted though a watch named it.
#[test]
fn a_file_moved_that_nothing_named_is_found_by_the_minutes_listing_and_counted() {
    let (dir, store) = store();
    let presence = dir.path().join("mesh/presence");
    // A watch that stands and hears nothing, as one that misses a
    // change does: no watcher is made, so nothing names a file
    // another process writes.
    let _deaf = store.reading.watch();
    put(&store, "s-own", "first");
    let start = Instant::now();
    let read = |seconds: u64| scanned(&store, start, seconds).0;
    assert_eq!(read(0), ["s-own"], "the first reading");
    let said = || crate::lines::said_holding("moved that nothing named");
    for minute in 1..=11_u64 {
        let session = format!("s-unheard-{minute:02}");
        write_over(&presence, &session, &far(&session));
        assert!(
            !read(minute * 60 - 1).contains(&session),
            "told of nothing, a look inside the minute opens no file: {session}"
        );
        assert!(
            read(minute * 60).contains(&session),
            "the minute's listing finds the file no watch told of: {session}"
        );
        // One is counted by the listing after the one that found it,
        // once nothing has named it, and said at the first and the
        // tenth.
        let lines = match minute {
            1 => 0,
            2..=10 => 1,
            _ => 2,
        };
        assert_eq!(said().len(), lines, "said by minute {minute}: {:?}", said());
    }
    let said = said();
    assert!(
        said[0].contains("1 so far"),
        "the first is said with how many: {}",
        said[0]
    );
    assert!(
        said[1].contains("10 so far"),
        "and the tenth with how many: {}",
        said[1]
    );
}

// Its own fault: a file a look couldn't read, left until something
// names it or the minute's listing comes, so its session reads as
// gone for up to a minute though its file stands.
#[test]
fn a_file_a_look_couldnt_read_is_tried_by_the_next_though_nothing_names_it() {
    let (_dir, store) = store();
    let _deaf = store.reading.watch();
    put(&store, "s-near", "first");
    put(&store, "s-bad", "first");
    let fails = |how: Option<io::ErrorKind>| {
        *store.counted.failing.lock().expect("the knob") =
            how.map(|kind| ("s-bad.json".to_owned(), kind));
    };
    let tried = || store.counted.tried.load(Ordering::Relaxed);
    let start = Instant::now();
    fails(Some(io::ErrorKind::Other));
    let short = read_as(&["s-near"], false);
    assert_eq!(scanned(&store, start, 0), short, "short at the first");
    let (listed, before) = (store.presence_listings(), tried());
    assert_eq!(scanned(&store, start, 1), short, "and at the next");
    assert_eq!(
        tried() - before,
        1,
        "the file left unread is tried by the next look"
    );
    fails(None);
    assert_eq!(
        scanned(&store, start, 2),
        read_as(&["s-bad", "s-near"], true),
        "and read once it reads"
    );
    assert_eq!(
        store.presence_listings() - listed,
        0,
        "each by its name, the folder not listed"
    );
}

// A pin: with no watch standing nothing names a file, so each reading
// lists the folder, as a command's store and a dialled link's do.
#[test]
fn with_no_watch_standing_each_reading_lists_the_folder() {
    let (dir, store) = store();
    let presence = dir.path().join("mesh/presence");
    put(&store, "s-own", "first");
    assert_eq!(sessions(&store), ["s-own"], "the first reading");
    let listed = store.presence_listings();
    write_over(&presence, "s-far", &far("s-far"));
    assert_eq!(
        sessions(&store),
        ["s-far", "s-own"],
        "a file another process wrote is read at once"
    );
    fs::remove_file(presence.join("s-far.json")).expect("taken away");
    assert_eq!(sessions(&store), ["s-own"], "and one taken away");
    assert_eq!(
        store.presence_listings() - listed,
        2,
        "each reading lists the folder while none watches it"
    );
}

/// The title `store` reads of `session` at a scan of its presence
/// folder made at `now`.
fn title_at(store: &Folders, now: Instant, session: &str) -> Option<String> {
    let records = store.presence_records_at(now);
    let mut read = records.read.iter().map(|(body, _)| body);
    let body = read.find(|body| body["session"] == session)?;
    Some(body.get("title")?.as_str()?.to_owned())
}

// A pin: scans run beside each other, the node's one thread never
// waiting on another's, and what an older one read of a file never
// stands over what a newer one kept of it. The older is held, the
// file moves and is read beside it, and a scan after both, told of
// another file alone, holds the newer word.
#[test]
fn what_an_older_scan_read_never_stands_over_what_a_newer_one_kept() {
    let (dir, store) = store();
    let presence = dir.path().join("mesh/presence");
    // A watch that stands, told here of each change as a watcher
    // tells it.
    let _watch = store.reading.watch();
    let told = |session: &str| {
        let path = presence.join(format!("{session}.json"));
        let event = Event::new(EventKind::Any).add_path(path);
        moves(&store.reading, &presence, &Ok(event));
    };
    let wrote = |title: &str| {
        let said = json!({"session": "s-moving", "title": title});
        write_over(&presence, "s-moving", &said);
        told("s-moving");
    };
    let now = Instant::now();
    let read = || title_at(&store, now, "s-moving");
    wrote("first");
    assert_eq!(read().as_deref(), Some("first"), "the first reading");
    wrote("older");
    let (begun, begins) = mpsc::channel();
    let (open, opens) = mpsc::channel();
    *store.scan_gate.lock().expect("the gate") = Some((begun, opens));
    let held = std::thread::spawn({
        let store = store.clone();
        move || title_at(&store, now, "s-moving")
    });
    begins.recv_timeout(WITHIN).expect("the older scan is held");
    wrote("newer");
    assert_eq!(
        read().as_deref(),
        Some("newer"),
        "a scan beside the held one reads what moved since"
    );
    open.send(()).expect("the held scan goes on");
    assert_eq!(
        held.join().expect("the held scan ends").as_deref(),
        Some("newer"),
        "the older scan answers what stands kept"
    );
    write_over(&presence, "s-beside", &far("s-beside"));
    told("s-beside");
    assert_eq!(
        read().as_deref(),
        Some("newer"),
        "and a scan after both, told of another file alone, holds the newer word"
    );
}

/// Holds the next look of `store` once it has read its files and
/// before it keeps them, on a thread of its own, and answers once it
/// is held: what lets it go on, and the sessions it then reads.
fn held_look(store: &Folders) -> (mpsc::Sender<()>, std::thread::JoinHandle<Vec<String>>) {
    let (begun, begins) = mpsc::channel();
    let (open, opens) = mpsc::channel();
    *store.scan_gate.lock().expect("the gate") = Some((begun, opens));
    let held = std::thread::spawn({
        let store = store.clone();
        move || sessions(&store)
    });
    begins.recv_timeout(WITHIN).expect("the look is held");
    (open, held)
}

// Its own fault: a look that takes the names told and leaves a look
// beside it none, so a reading made while it is under way is the
// folder as it stood before the store's own write: a presence the
// store kept is left out of it, and one it let go stands in it.
#[test]
fn a_look_beside_one_under_way_looks_at_the_files_that_one_took() {
    let (_dir, store) = store();
    let _watch = store.reading.watch();
    put(&store, "s-stands", "first");
    assert_eq!(sessions(&store), ["s-stands"], "the first reading");
    let listed = store.presence_listings();

    put(&store, "s-kept", "first");
    let (open, held) = held_look(&store);
    assert_eq!(
        sessions(&store),
        ["s-kept", "s-stands"],
        "a presence the store kept before either look began"
    );
    open.send(()).expect("the held look goes on");
    assert_eq!(
        held.join().expect("the held look ends"),
        ["s-kept", "s-stands"],
        "the held look reads it too"
    );

    store.remove_presence("s-kept", "tern").expect("let go");
    let (open, held) = held_look(&store);
    assert_eq!(
        sessions(&store),
        ["s-stands"],
        "a presence the store let go before either look began"
    );
    open.send(()).expect("the held look goes on");
    assert_eq!(
        held.join().expect("the held look ends"),
        ["s-stands"],
        "the held look reads it gone too"
    );
    assert_eq!(
        store.presence_listings() - listed,
        0,
        "each read by its name, the folder not listed"
    );
}

// Its own fault: a look that mends what waits unread before it
// learns whether its word of a file is kept, and answers what stands
// kept as whole by what it read itself. An older look that read a
// file then takes away the mark a newer one left on finding it
// unread: the file is neither kept nor waited on nor named, the
// older look's reading stands as whole without it, and its session
// reads as gone until the minute's listing, though its file stands.
#[test]
fn a_file_a_newer_look_left_unread_waits_though_an_older_look_read_it() {
    let (_dir, store) = store();
    let _watch = store.reading.watch();
    put(&store, "s-stands", "first");
    assert_eq!(sessions(&store), ["s-stands"], "the first reading");
    let listed = store.presence_listings();
    let fails = |how: Option<io::ErrorKind>| {
        *store.counted.failing.lock().expect("the knob") =
            how.map(|kind| ("s-kept.json".to_owned(), kind));
    };

    put(&store, "s-kept", "first");
    let (open, held) = held_look(&store);
    fails(Some(io::ErrorKind::Other));
    assert_eq!(
        sessions(&store),
        ["s-stands"],
        "a look beside the held one can't read the file that one read"
    );
    open.send(()).expect("the held look goes on");
    assert_eq!(
        held.join().expect("the held look ends"),
        ["s-stands"],
        "the held look's word of the file yields to the newer"
    );
    fails(None);
    assert_eq!(
        sessions(&store),
        ["s-kept", "s-stands"],
        "the file, untouched and named by nothing, is read at the next reading"
    );
    assert_eq!(
        store.presence_listings() - listed,
        0,
        "by its name, the folder not listed"
    );
}
